mod block;
mod transaction;

use block::Block;
use crate::transaction::Transaction;
// use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    let tx1 = Transaction::new("Alice".into(), "Bob".into(), 50.0);
    let tx2 = Transaction::new("Bob".into(), "Charlie".into(), 20.0);
    let tx3 = Transaction::new("Charlie".into(), "Dave".into(), 30.0);
    let tx4 = Transaction::new("Dave".into(), "Eve".into(), 40.0);

    let mut genesis_block = Block::new(0, vec![tx1, tx2], "0".to_string());

    println!("Mining genesis block...");
    genesis_block.mine_block("0000");
    println!("Genesis: {:#?}", genesis_block);

    let mut second_block = Block::new(1, vec![tx3], genesis_block.hash.to_string());

    println!("Mining second block...");
    second_block.mine_block("0000");
    println!("Second block: {:#?}", second_block);
}