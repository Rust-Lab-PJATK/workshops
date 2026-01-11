// Napraw działanie poniższego kodu, aby uniknąć zakleszczenia (deadlock).

use std::sync::Arc;
use tokio::sync::Mutex;
use tokio::time::{sleep, Duration};

struct Account {
    name: String,
    balance: u32,
}

type SharedAccount = Arc<Mutex<Account>>;

async fn transfer(from: SharedAccount, to: SharedAccount, amount: u32) {
    let mut from_guard = from.lock().await;
    println!("Zablokowano konto: {} (nadawca)", from_guard.name);

    sleep(Duration::from_millis(100)).await;

    println!("Próba zablokowania konta odbiorcy dla przelewu z: {}", from_guard.name);
    let mut to_guard = to.lock().await;
    println!("Zablokowano konto: {} (odbiorca)", to_guard.name);

    if from_guard.balance >= amount {
        from_guard.balance -= amount;
        to_guard.balance += amount;
        println!("Przelew wykonany z {} do {}", from_guard.name, to_guard.name);
    } else {
        println!("Brak środków na koncie {}", from_guard.name);
    }
}

#[tokio::main]
async fn main() {
    let account_alice = Arc::new(Mutex::new(Account { name: "Alice".to_string(), balance: 1000 }));
    let account_bob = Arc::new(Mutex::new(Account { name: "Bob".to_string(), balance: 1000 }));

    // Przelew 1: Alice -> Bob
    let t1 = tokio::spawn(transfer(
        account_alice.clone(),
        account_bob.clone(),
        100
    ));

    // Przelew 2: Bob -> Alice
    let t2 = tokio::spawn(transfer(
        account_bob.clone(),
        account_alice.clone(),
        200
    ));

    let _ = tokio::join!(t1, t2);

    println!("Koniec operacji!");
}