use turso::sync::Builder;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Подключаемся к локальной базе app.db и указываем адрес нашего локального сервера
    let db = Builder::new_remote("app.db")
        .with_remote_url("http://127.0.0.1:8080")
        .build()
        .await?;

    let mut conn = db.connect().await?;

    // 2. Создаем таблицу
    conn.execute(
        "CREATE TABLE IF NOT EXISTS agents (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            status TEXT DEFAULT 'idle'
        )",
        (),
    ).await?;

    // 3. Вставляем запись локально
    conn.execute(
        "INSERT INTO agents (name, status) VALUES (?1, ?2)",
        ("agent-gamma", "synced"),
    ).await?;
    println!("Локальная запись agent-gamma добавлена.");

    // 4. Отправляем локальные изменения на сервер
    db.push().await?;
    println!("Push успешно: локальные изменения отправлены.");

    // 5. Получаем изменения с сервера
    let changed = db.pull().await?;
    println!("Pull выполнен. Получены изменения: {}", changed);

    // 6. Смотрим статистику
    let stats = db.stats().await?;
    println!("Отправлено байт: {}", stats.network_sent_bytes);
    println!("Получено байт: {}", stats.network_received_bytes);
    println!("Размер WAL: {} байт", stats.main_wal_size);

    // 7. Checkpoint для сжатия WAL
    db.checkpoint().await?;
    println!("Checkpoint завершён, WAL сжат.");

    Ok(())
}