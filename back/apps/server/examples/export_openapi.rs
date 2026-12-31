fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (_, schema) = miolo_server::router().split_for_parts();
    println!("{}", schema.to_pretty_json()?);
    Ok(())
}
