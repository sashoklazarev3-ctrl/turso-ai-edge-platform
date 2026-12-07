use std::sync::Arc;
use std::time::Instant;
use turso::Builder;
use tokio::task;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db = Builder::new_local(":memory:").build().await?;
    let conn = db.connect()?;

    // PRAGMA возвращает строку, поэтому используем query, а не execute
    let mut pragma_rows = conn.query("PRAGMA journal_mode = 'mvcc'", ()).await?;
    while pragma_rows.next().await?.is_some() {
        // просто проглатываем результат
    }

    conn.execute(
        "CREATE TABLE counters (id INTEGER PRIMARY KEY, value INTEGER)",
        (),
    ).await?;

    for i in 0..16 {
        conn.execute(
            "INSERT INTO counters (id, value) VALUES (?1, 0)",
            (i,),
        ).await?;
    }
    println!("База готова, MVCC включен. Запускаем 16 параллельных транзакций...");

    let db_arc = Arc::new(db);
    let start = Instant::now();

    let mut handles = vec![];
    for i in 0..16 {
        let db_clone = Arc::clone(&db_arc);
        let handle = task::spawn(async move {
            let conn = db_clone.connect().unwrap();

            // Явно используем BEGIN CONCURRENT вместо conn.transaction()
            conn.execute("BEGIN CONCURRENT", ()).await.unwrap();

            let result = conn.execute(
                "UPDATE counters SET value = value + 1 WHERE id = ?1",
                (i,),
            ).await;

            match result {
                Ok(_) => {
                    conn.execute("COMMIT", ()).await.unwrap();
                }
                Err(e) => {
                    let _ = conn.execute("ROLLBACK", ()).await;
                    // В случае конфликта (маловероятно при разных строках) можно повторить
                    eprintln!("Transaction failed for id {}: {:?}", i, e);
                }
            }
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.await?;
    }

    let duration = start.elapsed();
    println!("Все 16 транзакций завершены за: {:?}", duration);

    let mut rows = conn.query("SELECT SUM(value) FROM counters", ()).await?;
    if let Some(row) = rows.next().await? {
        let sum: i64 = row.get(0)?;
        println!("Сумма всех значений: {} (ожидалось 16)", sum);
    }

    Ok(())
}