use clap::Parser;
use sha2::{Digest, Sha256};
use std::{
    error::Error,
    io::{Error as IOError, Read},
};
use transaction::{Amount, Input, Output, Transaction};

use crate::transaction::Txid;

mod transaction;

#[derive(Parser)]
#[command(name = "Bitcoin Transaction Decoder")]
#[command(version = "1.0")]
#[command(about = "Bitcoing Trasnaction Decoder", long_about = None)]
struct Cli {
    #[arg(required = true, help = "(string, required) Raw Transaction Hex")]
    transaction_hex: String,
}

fn read_u32(transaction_bytes: &mut &[u8]) -> Result<u32, IOError> {
    let mut version_bytes = [0u8; 4];
    transaction_bytes.read(&mut version_bytes)?;
    Ok(u32::from_le_bytes(version_bytes))
}

fn read_amount(transaction_bytes: &mut &[u8]) -> Result<Amount, IOError> {
    let mut version_bytes = [0u8; 8];
    transaction_bytes.read(&mut version_bytes)?;
    Ok(Amount::from_sat(u64::from_le_bytes(version_bytes)))
}

fn read_compact_size(transaction_bytes: &mut &[u8]) -> Result<u64, IOError> {
    let mut compact_size = [0_u8; 1];
    transaction_bytes.read(&mut compact_size)?;

    match compact_size[0] {
        0..=252 => Ok(compact_size[0] as u64),
        253 => {
            let mut buffer = [0; 2];
            transaction_bytes.read(&mut buffer)?;
            Ok(u16::from_le_bytes(buffer) as u64)
        }
        254 => {
            let mut buffer = [0; 4];
            transaction_bytes.read(&mut buffer)?;
            Ok(u32::from_le_bytes(buffer) as u64)
        }
        255 => {
            let mut buffer = [0; 8];
            transaction_bytes.read(&mut buffer)?;
            Ok(u64::from_le_bytes(buffer))
        }
    }
}

fn read_transaction_id(transaction_bytes: &mut &[u8]) -> Result<Txid, IOError> {
    let mut buffer = [0_u8; 32];
    transaction_bytes.read(&mut buffer)?;
    Ok(Txid::from_bytes(buffer))
}

fn read_script(transaction_bytes: &mut &[u8]) -> Result<String, IOError> {
    let script_size = read_compact_size(transaction_bytes)? as usize;
    let mut buffer = vec![0_u8; script_size];
    transaction_bytes.read(&mut buffer[..])?;
    Ok(hex::encode(buffer))
}

fn hash_raw_transaction(raw_transaction: &[u8]) -> Txid {
    let mut hasher = Sha256::new();
    hasher.update(&raw_transaction);
    let hash1 = hasher.finalize();

    let mut hasher = Sha256::new();
    hasher.update(&hash1);
    let hash2 = hasher.finalize();

    Txid::from_bytes(hash2.into())
}

fn decode(transaction_hex: String) -> Result<String, Box<dyn Error>> {
    let transaction_bytes =
        hex::decode(transaction_hex).map_err(|e| format!("Hex Decode Error: {}", e))?;
    let mut transaction_bytes = transaction_bytes.as_slice();

    let version = read_u32(&mut transaction_bytes)?;

    let number_of_inputs = read_compact_size(&mut transaction_bytes)?;
    let mut inputs = vec![];

    for _ in 0..number_of_inputs {
        let texid = read_transaction_id(&mut transaction_bytes)?;
        let output_index = read_u32(&mut transaction_bytes)?;
        let script_sig = read_script(&mut transaction_bytes)?;
        let sequence = read_u32(&mut transaction_bytes)?;

        inputs.push(Input {
            texid,
            output_index,
            script_sig,
            sequence,
        });
    }

    let number_of_outputs = read_compact_size(&mut transaction_bytes)?;
    let mut outputs = vec![];

    for _ in 0..number_of_outputs {
        let amount = read_amount(&mut transaction_bytes)?;
        let script_pubkey = read_script(&mut transaction_bytes)?;

        outputs.push(Output {
            amount,
            script_pubkey,
        });
    }

    let lock_time = read_u32(&mut transaction_bytes)?;
    let transaction_id = hash_raw_transaction(&transaction_bytes);

    let transaction = Transaction {
        version,
        inputs,
        outputs,
        lock_time,
        transaction_id,
    };

    Ok(serde_json::to_string_pretty(&transaction)?)
}

fn main() {
    // let transaction_hex = "0100000002db05b7c0ae7ba749ea098c2f793d5df88b3c45e60801e7bbdef4a28a9d743d35010000006b483045022100b24873412b387cf7e05a66580361b0a27123c137384176fc4bf4927da67b5c8002204cd699d14c731050f9c62e0526d12919748467cbcd363ae223dc43acff8d0ac9012103ed9fce21c41e5d90fc1bac43700cecd4fc23497bc3deddb743f5d36b89f146faffffffff6518d8aed0043090ebc77b1da5186a56b0967094b7120bac6f89bf6b8fd64013020000006a47304402204ffb1e777c4b4c7ba35c0e1150d6fa7e7b3e70bf65d821b20bbf9564a9fad0840220024154d5ce18a7ac2f549334206ce8ebb11af2cf404cbc0937b8440cc89ac4cb012102bef221043bfe231d62df238e6832ba01e7cbcb7908b57594fb93efcb9f490acaffffffff02ba681a00000000001976a9148994892bdd2d80f93438e2ee926aa05eaef1ddd888ac87d30000000000001976a914e85402bee98970d989831d5bde417b61497c2be488ac00000000";
    let cli = Cli::parse();

    match decode(cli.transaction_hex) {
        Ok(json) => println!("{}", json),
        Err(e) => eprintln!("{}", e),
    }
}

#[cfg(test)]
mod test {
    use super::read_compact_size;
    use std::io::Error;

    #[test]
    fn test_read_compact_size() -> Result<(), Error> {
        let mut bytes = [1u8].as_slice();
        let count = read_compact_size(&mut bytes)?;
        assert_eq!(count, 1u64);

        let mut bytes = [253_u8, 0, 1].as_slice();
        let count = read_compact_size(&mut bytes)?;
        assert_eq!(count, 256_u64);

        let mut bytes = [254_u8, 0, 0, 0, 1].as_slice();
        let count = read_compact_size(&mut bytes)?;
        assert_eq!(count, 256_u64.pow(3));

        let mut bytes = [255_u8, 0, 0, 0, 0, 0, 0, 0, 1].as_slice();
        let count = read_compact_size(&mut bytes)?;
        assert_eq!(count, 256_u64.pow(7));

        let hex = "fd204e";
        let bytes = hex::decode(hex).unwrap();
        let mut bytes = bytes.as_slice();
        let count = read_compact_size(&mut bytes)?;
        assert_eq!(count, 20_000_u64);
        Ok(())
    }
}
