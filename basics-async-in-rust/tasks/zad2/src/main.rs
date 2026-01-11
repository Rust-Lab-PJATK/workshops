// Stwórz funkcję async fn snail(name: &str, duration: u64), która:
// * Wypisuje: "Ślimak [name] ruszył!"
// * Czeka asynchronicznie (tokio::time::sleep) przez podaną liczbę sekund
// * Wypisuje: "Ślimak [name] dotarł do mety!"
// W main:
// * Wariant A (Sekwencyjny): Uruchom dwa ślimaki jeden po drugim używając .await. Zmierz czas wykonania
// * Wariant B (Współbieżny): Użyj tokio::spawn, aby wypuścić dwa ślimaki "równocześnie"

fn main() {
    println!("Hello, world!");
}
