use nybbles::Nibbles;

fn main() {
    // Create nibbles from a byte array
    let nibbles = Nibbles::from_nibbles(&[0x0A, 0x0B, 0x0C, 0x0D]);
    println!("Nibbles: {:?}", nibbles);

    // Basic iteration
    println!("\nBasic iteration:");
    for (i, nibble) in nibbles.iter().enumerate() {
        println!("  Index {}: 0x{:X}", i, nibble);
    }

    // Collect into a vector
    let collected: Vec<u8> = nibbles.iter().collect();
    println!("\nCollected: {:?}", collected);

    // Double-ended iteration
    println!("\nDouble-ended iteration:");
    let mut iter = nibbles.iter();
    println!("  First: {:?}", iter.next());
    println!("  Last: {:?}", iter.next_back());
    println!("  Second: {:?}", iter.next());
    println!("  Third: {:?}", iter.next());
    println!("  Remaining: {:?}", iter.next());

    // Iterator methods
    println!("\nIterator methods:");
    let nibbles = Nibbles::from_nibbles(&[0x01, 0x02, 0x03, 0x04, 0x05]);
    println!("  Count: {}", nibbles.iter().count());
    println!("  Last: {:?}", nibbles.iter().last());
    println!("  Nth(2): {:?}", nibbles.iter().nth(2));

    // Empty nibbles
    println!("\nEmpty nibbles:");
    let empty = Nibbles::new();
    let empty_iter: Vec<u8> = empty.iter().collect();
    println!("  Empty iterator: {:?}", empty_iter);
}
