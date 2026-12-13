fn main() -> std::io::Result<()> {
    println!("cargo:rerun-if-changed=./spec");

    struct Parser;

    impl broto_buff::Parse for Parser {
        type Error = yaml_serde::Error;
        fn parse(
            &self,
            content: &impl AsRef<str>,
        ) -> Result<broto_buff::Specification, Self::Error> {
            yaml_serde::from_str(content.as_ref())
        }
    }

    // Generated into OUT_DIR, and included from `main.rs` as one file.
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let options = broto_buff::Options::new()
        .version(false)
        .inline(out.join("generated.rs"));
    broto_buff::generate_with(Parser, "./spec", out.join("api"), "yaml", &options)?;

    Ok(())
}
