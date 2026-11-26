fn main() {
    let deposit: u32 = 2500;
    let first_transaction: u32 = 3200;
    let first_transaction_fee: u32 = 25;
    let second_transaction: u32 = 1800;
    let second_transaction_fee: u32 = 25;
    let mut balance: u32 = 10000;
    println!("initial balance {}", balance);
    balance = balance + deposit;
    println!("balance after deposit {}", balance);
    balance = balance - first_transaction - first_transaction_fee;
    println!("balance after first transaction {}", balance);
    balance = balance - second_transaction - second_transaction_fee;
    println!("balance after second transaction {}", balance);
    println!(
        "Total transaction fees: {}",
        first_transaction_fee + second_transaction_fee
    );
    println!(
        "Average transaction amount: {}",
        (first_transaction as f64 + second_transaction as f64) / (2 as f64)
    );
    println!("Final balance: {}", balance);
    println!("Sufficient balance: {}", balance >= 5000);
}
