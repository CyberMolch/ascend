fn main() {
    embed_resource::compile("assets/ascend.rc", embed_resource::NONE).manifest_required().unwrap();
}
