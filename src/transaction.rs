#[derive(Debug)]
pub struct Transaction {
    pub sender: String,
    pub recipient: String,
    pub amount: f64,
}

impl Transaction {
    pub fn new(sender: String, recipient: String, amount: f64) -> Self {
        Transaction {
            sender,
            recipient,
            amount,
        }
    }
    pub fn to_string_data(&self) -> String {
        format!("{}{}{}", self.sender, self.recipient, self.amount)
    }
}