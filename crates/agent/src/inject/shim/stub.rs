//! `CertGetCertificateContextProperty` as machine code for an x64 or an x86 process. Both build the UTF-16
//! `"SHA256"` on the stack and hold no data: the bytes depend only on the two addresses they call.

use windows_sys::Win32::Security::Cryptography::CERT_SHA256_HASH_PROP_ID;

const PROPERTY: u8 = CERT_SHA256_HASH_PROP_ID as u8;
/// `"SHA256"` and two NULs, UTF-16LE, as dwords from the lowest address.
const SHA256: [u32; 4] = [0x0048_0053, 0x0032_0041, 0x0036_0035, 0];

/// Property 107 is `CryptHashCertificate2(L"SHA256", ...)` of the certificate's encoded bytes; any other call, or a
/// NULL certificate or size, jumps to `original`. Both addresses are the target's.
pub(super) fn build(wow64: bool, original: usize, hash: usize) -> Vec<u8> {
    if wow64 { x86(original as u32, hash as u32) } else { x64(original as u64, hash as u64) }
}

/// Bytes with short jumps to one label, `miss`, placed where it is called.
#[derive(Default)]
struct Code {
    bytes: Vec<u8>,
    jumps: Vec<usize>,
}

impl Code {
    fn put(&mut self, bytes: &[u8]) -> &mut Self {
        self.bytes.extend_from_slice(bytes);
        self
    }

    fn jump(&mut self, opcode: u8) -> &mut Self {
        self.put(&[opcode, 0]);
        self.jumps.push(self.bytes.len() - 1);
        self
    }

    /// Every jump so far lands here; the stubs stay far under a short jump's reach.
    fn miss(&mut self) -> &mut Self {
        let here = self.bytes.len();
        for &at in &self.jumps {
            self.bytes[at] = (here - (at + 1)) as u8;
        }
        self
    }
}

/// Win64: rcx cert, edx property, r8 data, r9 size. The call's frame is 32 bytes of shadow space, three stack
/// arguments and the 16-byte string; the entry's 8 mod 16 stack is aligned again by the 0x48.
fn x64(original: u64, hash: u64) -> Vec<u8> {
    let mut code = Code::default();
    code.put(&[0x83, 0xFA, PROPERTY]).jump(0x75); // cmp edx, 107; jne miss
    code.put(&[0x48, 0x85, 0xC9]).jump(0x74); // test rcx, rcx; jz miss
    code.put(&[0x4D, 0x85, 0xC9]).jump(0x74); // test r9, r9; jz miss
    code.put(&[0x48, 0x83, 0xEC, 0x48]); // sub rsp, 0x48
    code.put(&[0x8B, 0x41, 0x10]); // mov eax, [rcx+0x10]: cbCertEncoded
    code.put(&[0x48, 0x89, 0x44, 0x24, 0x20]); // mov [rsp+0x20], rax: cbData
    code.put(&[0x4C, 0x89, 0x44, 0x24, 0x28]); // mov [rsp+0x28], r8: pbHash
    code.put(&[0x4C, 0x89, 0x4C, 0x24, 0x30]); // mov [rsp+0x30], r9: pcbHash
    code.put(&[0x4C, 0x8B, 0x49, 0x08]); // mov r9, [rcx+8]: pbData = pbCertEncoded
    for (at, word) in (0x38u8..).step_by(4).zip(SHA256) {
        code.put(&[0xC7, 0x44, 0x24, at]).put(&word.to_le_bytes()); // mov dword [rsp+at], word
    }
    code.put(&[0x48, 0x8D, 0x4C, 0x24, 0x38]); // lea rcx, [rsp+0x38]: the algorithm
    code.put(&[0x31, 0xD2, 0x45, 0x31, 0xC0]); // xor edx, edx; xor r8d, r8d: flags, reserved
    code.put(&[0x48, 0xB8]).put(&hash.to_le_bytes()).put(&[0xFF, 0xD0]); // mov rax, hash; call rax
    code.put(&[0x48, 0x83, 0xC4, 0x48, 0xC3]); // add rsp, 0x48; ret
    code.miss().put(&[0x48, 0xB8]).put(&original.to_le_bytes()).put(&[0xFF, 0xE0]); // mov rax, original; jmp rax
    code.bytes
}

/// stdcall: `[esp+4]` cert, `+8` property, `+12` data, `+16` size. The string goes under the seven arguments, which
/// `CryptHashCertificate2` pops; the stub drops the string and the caller's four.
fn x86(original: u32, hash: u32) -> Vec<u8> {
    let mut code = Code::default();
    code.put(&[0x83, 0x7C, 0x24, 0x08, PROPERTY]).jump(0x75); // cmp dword [esp+8], 107; jne miss
    code.put(&[0x8B, 0x44, 0x24, 0x04, 0x85, 0xC0]).jump(0x74); // mov eax, [esp+4]; test eax, eax; jz miss
    code.put(&[0x8B, 0x4C, 0x24, 0x10, 0x85, 0xC9]).jump(0x74); // mov ecx, [esp+16]; test ecx, ecx; jz miss
    code.put(&[0x8B, 0x54, 0x24, 0x0C]); // mov edx, [esp+12]
    for word in SHA256.iter().rev() {
        code.put(&[0x68]).put(&word.to_le_bytes()); // push word
    }
    code.put(&[0x51, 0x52]); // push ecx; push edx: pcbHash, pbHash
    code.put(&[0xFF, 0x70, 0x08, 0xFF, 0x70, 0x04]); // push [eax+8]; push [eax+4]: cbData, pbData
    code.put(&[0x6A, 0x00, 0x6A, 0x00]); // push 0; push 0: reserved, flags
    code.put(&[0x8D, 0x44, 0x24, 0x18, 0x50]); // lea eax, [esp+24]; push eax: the algorithm
    code.put(&[0xB8]).put(&hash.to_le_bytes()).put(&[0xFF, 0xD0]); // mov eax, hash; call eax
    code.put(&[0x83, 0xC4, 0x10, 0xC2, 0x10, 0x00]); // add esp, 16; ret 16
    code.miss().put(&[0xB8]).put(&original.to_le_bytes()).put(&[0xFF, 0xE0]); // mov eax, original; jmp eax
    code.bytes
}
