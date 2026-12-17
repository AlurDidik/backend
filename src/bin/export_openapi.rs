fn main() {
    let doc = backend::merged_openapi();
    println!(
        "{}",
        serde_json::to_string_pretty(&doc).expect("serialize openapi")
    );
}
