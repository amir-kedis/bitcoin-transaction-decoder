use std::io::Read;

#[allow(unused_variables)]
fn read_version(bytes_slice: &mut &[u8]) -> u32 {
    let mut version_bytes = [0u8; 4];
    bytes_slice.read(&mut version_bytes).unwrap();
    u32::from_le_bytes(version_bytes)
}

fn main() {
    let transaction_hex = "0100000001abcdef";
    let transaction_bytes = hex::decode(transaction_hex).unwrap();
    let mut bytes_slice = transaction_bytes.as_slice();

    let version = read_version(&mut bytes_slice);
    println!("Version: {}!", version);
}
