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
    // let transaction_hex = "0100000002db05b7c0ae7ba749ea098c2f793d5df88b3c45e60801e7bbdef4a28a9d743d35010000006b483045022100b24873412b387cf7e05a66580361b0a27123c137384176fc4bf4927da67b5c8002204cd699d14c731050f9c62e0526d12919748467cbcd363ae223dc43acff8d0ac9012103ed9fce21c41e5d90fc1bac43700cecd4fc23497bc3deddb743f5d36b89f146faffffffff6518d8aed0043090ebc77b1da5186a56b0967094b7120bac6f89bf6b8fd64013020000006a47304402204ffb1e777c4b4c7ba35c0e1150d6fa7e7b3e70bf65d821b20bbf9564a9fad0840220024154d5ce18a7ac2f549334206ce8ebb11af2cf404cbc0937b8440cc89ac4cb012102bef221043bfe231d62df238e6832ba01e7cbcb7908b57594fb93efcb9f490acaffffffff02ba681a00000000001976a9148994892bdd2d80f93438e2ee926aa05eaef1ddd888ac87d30000000000001976a914e85402bee98970d989831d5bde417b61497c2be488ac00000000";
    let cli = Cli::parse();

    match bitcoin_transaction_decoder::decode(cli.transaction_hex) {
        Ok(json) => println!("{}", json),
        Err(e) => eprintln!("{}", e),
    }
}
