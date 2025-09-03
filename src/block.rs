use sha2::{Sha256, Digest};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::transaction::Transaction;

#[derive(Debug)]
pub struct Block {
    pub index: u64,
    pub timestamp: u64,
    pub transactions: Vec<Transaction>,
    pub previous_hash: String,
    pub nonce: u64,
    pub hash: String,
}

impl Block {
    pub fn new(index: u64, transactions: Vec<Transaction>, previous_hash: String) -> Self {
        let timestamp = get_current_timestamp();
        let nonce = 0;
        let hash = String::new();

        Block {
            index,
            timestamp,
            transactions,
            previous_hash,
            nonce,
            hash,
        }
    }

    pub fn calculate_hash(timestamp: u64, transactions: &Vec<Transaction>, previous_hash: &str, nonce: u64) -> String {
        let mut tx_data = String::new();
        for tx in transactions {
            tx_data += &tx.to_string_data();
        }
        let input = format!("{}{}{}{}", timestamp, tx_data, previous_hash, nonce);
        let result = Sha256::digest(input.as_bytes());
        hex::encode(result)
    }

    pub fn mine_block(&mut self, difficulty_prefix: &str) {
        loop {
            self.hash = Block::calculate_hash(self.timestamp, &self.transactions, &self.previous_hash, self.nonce);
            if self.hash.starts_with(difficulty_prefix) {
                break;
            }
            self.nonce += 1;
        }
    }

    pub fn is_valid(&self) -> bool {
        self.hash == Block::calculate_hash(self.timestamp, &self.transactions, &self.previous_hash, self.nonce)
    }
}

fn get_current_timestamp() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs()
}

