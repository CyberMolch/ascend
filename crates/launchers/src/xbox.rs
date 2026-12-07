use std::{
    collections::{HashMap, HashSet},
    fs, iter,
    path::{Path, PathBuf},
};

use sha2::{Digest, Sha256};

use super::{
    App, final_path,
    registry::{self, CLASSES_ROOT, LOCAL_MACHINE, View},
    same_path,
};

const PACKAGES: &str = r"Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\Repository\Packages";
const PACKAGE_DATA: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\AppModel\StateRepository\Cache\Package\Data";
const GAMING_PACKAGES: &str = r"SOFTWARE\Microsoft\GamingServices\PackageRepository\Package";
pub(crate) const MANIFEST: &str = "AppxManifest.xml";

/// A family's package: it also holds resource packs and bundles.
struct Package {
    /// The main package wins, x64 first: (main, x64).
    rank: (bool, bool),
    full: String,
    root: String,
}

/// Xbox and Microsoft Store games, keyed `uwp:<package family name>`.
pub fn apps(known: impl Fn(&str) -> bool) -> Vec<App> {
    let Some(packages) = registry::open(CLASSES_ROOT, PACKAGES, View::Wow64) else {
        return Vec::new();
    };
    let Ok(names) = packages.keys() else {
        return Vec::new();
    };
    let mut found: HashMap<String, Package> = HashMap::new();
    for full in names {
        let Some((family, arch, resource)) = parse(&full) else {
            continue;
        };
        let store_id = format!("uwp:{family}");
        let rank = (resource.is_empty(), arch == "x64");
        if !known(&store_id) || found.get(&store_id).is_some_and(|had| had.rank >= rank) {
            continue;
        }
        let root = registry::open(&packages, &full, View::Wow64).and_then(|key| registry::string(&key, "PackageRootFolder"));
        if let Some(root) = root {
            found.insert(store_id, Package { rank, full: full.to_lowercase(), root });
        }
    }
    let mut folders: HashMap<String, Vec<PathBuf>> = found.values().map(|package| (package.full.clone(), Vec::new())).collect();
    package_folders(&mut folders);
    let games = gaming_packages();
    let apps = found.into_iter().map(|(store_id, Package { full, root, .. })| {
        let root = PathBuf::from(root);
        // A GDK game's root links to the folder its files are in, on any drive: that folder is the install.
        let location = games.contains(&full).then(|| final_path(&root)).flatten().unwrap_or_else(|| root.clone());
        let mut app = App::new(store_id, location.clone());
        for folder in iter::once(root).chain(folders.remove(&full).unwrap_or_default()) {
            if !same_path(&folder, &location) && !app.alternates.iter().any(|had| same_path(had, &folder)) {
                app.alternates.push(folder);
            }
        }
        app
    });
    apps.collect()
}

/// The GDK games' packages by lower-cased full name: the Gaming Services' value names.
fn gaming_packages() -> HashSet<String> {
    let key = registry::open(LOCAL_MACHINE, GAMING_PACKAGES, View::Wow64);
    let values = key.as_ref().and_then(|key| key.values().ok()).into_iter().flatten();
    values.map(|(name, _)| name.to_lowercase()).collect()
}

/// Each package's other folders by lower-cased full name: a GDK game may run from its `InstalledLocation`
/// or a mutable copy rather than the package root.
fn package_folders(folders_by_full: &mut HashMap<String, Vec<PathBuf>>) {
    for (_, key) in registry::children(LOCAL_MACHINE, PACKAGE_DATA, View::Wow64) {
        let Some(full) = registry::string(&key, "PackageFullName").map(|full| full.to_lowercase()) else {
            continue;
        };
        let Some(slot) = folders_by_full.get_mut(&full) else {
            continue;
        };
        let folders = ["InstalledLocation", "MutableLink", "MutableLocation"].into_iter().filter_map(|name| registry::string(&key, name));
        *slot = folders.map(|folder| PathBuf::from(folder.replace('/', "\\").trim_end_matches('\\'))).collect();
    }
}

/// What a package's manifest names.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct Manifest {
    /// `<name>_<publisher id>` of its identity.
    pub(crate) family: Option<String>,
    pub(crate) first_app: Option<String>,
}

impl Manifest {
    /// The manifest in `dir`, empty when unreadable (blocking).
    pub(crate) fn read(dir: &Path) -> Self {
        fs::read_to_string(dir.join(MANIFEST)).map(|xml| Self::parse(&xml)).unwrap_or_default()
    }

    fn parse(xml: &str) -> Self {
        let Ok(doc) = roxmltree::Document::parse(xml) else { return Self::default() };
        let first = |tag: &str| doc.descendants().find(|node| node.has_tag_name(tag));
        let identity = first("Identity");
        let name = identity
            .and_then(|node| node.attribute("Name"))
            .filter(|name| name.bytes().all(|b| b.is_ascii_alphanumeric() || b".-".contains(&b)));
        let publisher = identity.and_then(|node| node.attribute("Publisher"));
        Self {
            family: name.zip(publisher).map(|(name, publisher)| format!("{name}_{}", publisher_id(publisher))),
            first_app: first("Application").and_then(|node| node.attribute("Id")).map(str::to_owned),
        }
    }
}

/// The manifest in `dir` of a package the user has (blocking).
pub(crate) fn package_in(dir: &Path) -> Option<Manifest> {
    let manifest = Manifest::read(dir);
    manifest.family.as_deref().is_some_and(registered).then_some(manifest)
}

/// Whether the user has a package of `family` (blocking).
fn registered(family: &str) -> bool {
    let Some(packages) = registry::open(CLASSES_ROOT, PACKAGES, View::Wow64) else {
        return false;
    };
    packages.keys().into_iter().flatten().any(|full| parse(&full).is_some_and(|(of, ..)| of.eq_ignore_ascii_case(family)))
}

/// Windows' publisher id: the first 64 bits of the UTF-16 publisher's SHA-256, in its base32 (13 digits).
fn publisher_id(publisher: &str) -> String {
    const DIGITS: &[u8; 32] = b"0123456789abcdefghjkmnpqrstvwxyz";
    let utf16: Vec<u8> = publisher.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let hash = Sha256::digest(&utf16);
    let bits = hash[..8].iter().fold(0u128, |bits, byte| (bits << 8) | u128::from(*byte)) << 1;
    (0..13).rev().map(|digit| char::from(DIGITS[(bits >> (digit * 5)) as usize & 31])).collect()
}

// Full name: name_version_arch_resourceId_publisherId; family: name_publisherId.
fn parse(full: &str) -> Option<(String, &str, &str)> {
    let parts: Vec<&str> = full.split('_').collect();
    let [name, _, arch, resource, publisher] = parts[..] else {
        return None;
    };
    Some((format!("{name}_{publisher}"), arch, resource))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_package_full_name() {
        let (family, arch, resource) = parse("Microsoft.Chelan_1.3385.0.0_x64__8wekyb3d8bbwe").unwrap();
        assert_eq!((family.as_str(), arch, resource), ("Microsoft.Chelan_8wekyb3d8bbwe", "x64", ""));
        let (_, _, pack) = parse("Game_1.0.0.0_neutral_split.scale-100_pub").unwrap();
        assert_eq!(pack, "split.scale-100");
        assert!(parse("not-a-package").is_none());
    }

    #[test]
    fn package_folders_of_this_machine_read_without_failing() {
        // Whatever is installed: only the read is checked, and that an unwanted package is not.
        let mut folders = HashMap::from([("no.such.package_1.0.0.0_x64__x".into(), Vec::new())]);
        package_folders(&mut folders);
        assert!(folders["no.such.package_1.0.0.0_x64__x"].is_empty());
    }

    #[test]
    fn a_manifest_names_its_family_and_first_application() {
        let manifest = |identity: &str| {
            let xml = format!(
                "\u{feff}<?xml version=\"1.0\"?><Package xmlns=\"urn:x\"><Identity {identity} Version=\"1.0.0.0\"/><Applications>
                <!-- <Application Id=\"Old\"/> --><Application Id = 'HaloMCC' Executable=\"mcc.exe\"/><Application Id=\"Other\"/>
                </Applications></Package>"
            );
            Manifest::parse(&xml)
        };
        let microsoft = manifest(
            r#"Name='Microsoft.Chelan' Publisher="CN=Microsoft&#x20;Corporation, O=Microsoft Corporation, L=Redmond, S=Washington, C=US""#,
        );
        assert_eq!(microsoft.family.as_deref(), Some("Microsoft.Chelan_8wekyb3d8bbwe"));
        assert_eq!(microsoft.first_app.as_deref(), Some("HaloMCC"), "a commented one is none");
        let quoted = manifest(
            r#"Name="Claude" Publisher="CN=&quot;Anthropic, PBC&quot;, O=&quot;Anthropic, PBC&quot;, L=San Francisco, S=California, C=US, SERIALNUMBER=4860621, OID.2.5.4.15=Private Organization, OID.1.3.6.1.4.1.311.60.2.1.2=Delaware, OID.1.3.6.1.4.1.311.60.2.1.3=US""#,
        );
        assert_eq!(quoted.family.as_deref(), Some("Claude_pzs8sxrjxfjjc"));
        assert_eq!(publisher_id("CN=Microsoft Windows, O=Microsoft Corporation, L=Redmond, S=Washington, C=US"), "cw5n1h2txyewy");
        assert_eq!(manifest(r#"Name="a\b" Publisher="CN=x""#).family, None, "a name is letters, digits, dots and dashes");
        assert_eq!(Manifest::parse("<Package"), Manifest::default());
    }

    /// Needs packages registered for this user with readable manifests (any desktop Windows).
    #[test]
    #[ignore]
    fn each_package_of_this_machine_is_found_by_its_own_manifest() {
        let packages = registry::open(CLASSES_ROOT, PACKAGES, View::Wow64).unwrap();
        for full in packages.keys().unwrap() {
            let (family, _, resource) = parse(&full).unwrap();
            let root = registry::open(&packages, &full, View::Wow64).and_then(|key| registry::string(&key, "PackageRootFolder"));
            let Some(root) = root.filter(|root| resource.is_empty() && Path::new(root).join(MANIFEST).is_file()) else { continue };
            let found = package_in(Path::new(&root)).and_then(|manifest| manifest.family);
            assert_eq!(found.map(|of| of.to_lowercase()), Some(family.to_lowercase()), "{root}");
        }
    }
}
