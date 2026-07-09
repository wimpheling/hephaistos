use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    heph::cli::run().await
}
