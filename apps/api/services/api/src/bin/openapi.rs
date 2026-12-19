//! Prints the `OpenAPI` document: `cargo run -p api --bin openapi > services/api/openapi.json`.

#![forbid(unsafe_code)]

fn main() {
    let (_, document) = api::app::build();
    match document.to_pretty_json() {
        Ok(json) => println!("{json}"),
        Err(error) => {
            eprintln!("cannot render the OpenAPI document: {error}");
            std::process::exit(1);
        }
    }
}
