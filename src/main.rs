use clap::Parser;

#[derive(Parser)]
#[command(name = "Bitcoin Transaction Decoder")]
#[command(version = "1.0")]
#[command(about = "Bitcoing Trasnaction Decoder", long_about = None)]
struct Cli {
    #[arg(required = true, help = "(string, required) Raw Transaction Hex")]
    transaction_hex: String,
}

fn main() {
    let cli = Cli::parse();

    match bitcoin_transaction_decoder::decode(cli.transaction_hex) {
        Ok(json) => println!("{}", json),
        Err(e) => eprintln!("{}", e),
    }
}
