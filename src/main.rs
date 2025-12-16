use std::io::Read;

fn read_version(transaction_bytes: &mut &[u8]) -> u32 {
    let mut version_bytes = [0u8; 4];
    transaction_bytes.read(&mut version_bytes).unwrap();
    u32::from_le_bytes(version_bytes)
}

fn read_compact_size(transaction_bytes: &mut &[u8]) -> u64 {
    let mut compact_size = [0_u8; 1];
    transaction_bytes.read(&mut compact_size).unwrap();

    match compact_size[0] {
        0..=252 => compact_size[0] as u64,
        253 => {
            let mut buffer = [0; 2];
            transaction_bytes.read(&mut buffer).unwrap();
            u16::from_le_bytes(buffer) as u64
        }
        254 => {
            let mut buffer = [0; 4];
            transaction_bytes.read(&mut buffer).unwrap();
            u32::from_le_bytes(buffer) as u64
        }
        255 => {
            let mut buffer = [0; 8];
            transaction_bytes.read(&mut buffer).unwrap();
            u64::from_le_bytes(buffer)
        }
    }
}

fn main() {
    let transaction_hex = "0100000001abcdef";
    let transaction_bytes = hex::decode(transaction_hex).unwrap();
    let mut transaction_bytes = transaction_bytes.as_slice();

    let version = read_version(&mut transaction_bytes);
    let number_of_inputs = read_compact_size(&mut transaction_bytes);

    println!("Version: {}!", version);
    println!("Number of inputs: {}!", number_of_inputs);
}

#[cfg(test)]
mod test {
    use super::read_compact_size;

    #[test]
    fn test_read_compact_size() {
        let mut bytes = [1u8].as_slice();
        let count = read_compact_size(&mut bytes);
        assert_eq!(count, 1u64);

        let mut bytes = [253_u8, 0, 1].as_slice();
        let count = read_compact_size(&mut bytes);
        assert_eq!(count, 256_u64);

        let mut bytes = [254_u8, 0, 0, 0, 1].as_slice();
        let count = read_compact_size(&mut bytes);
        assert_eq!(count, 256_u64.pow(3));

        let mut bytes = [255_u8, 0, 0, 0, 0, 0, 0, 0, 1].as_slice();
        let count = read_compact_size(&mut bytes);
        assert_eq!(count, 256_u64.pow(7));

        let hex = "fd204e";
        let bytes = hex::decode(hex).unwrap();
        let mut bytes = bytes.as_slice();
        let count = read_compact_size(&mut bytes);
        assert_eq!(count, 20_000_u64);
    }
}
