use std::fs;
use turso::Builder;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Инициализация мультитенантной платформы для AI-агентов...");
    fs::create_dir_all("tenant_dbs")?;

    // Список агентов (в реальности они приходят из вашей системы управления)
    let agents = vec!["agent-marketing", "agent-support", "agent-coder"];

    for agent_name in agents {
        // Формируем путь к изолированной базе для каждого агента
        let db_path = format!("tenant_dbs/{}.db", agent_name);
        
        // Создаём/подключаемся к БД
        let db = Builder::new_local(&db_path).build().await?;
        let mut conn = db.connect()?;

        // Инициализируем изолированную схему
        conn.execute(
            "CREATE TABLE IF NOT EXISTS memory (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                context TEXT NOT NULL
            )",
            (),
        ).await?;

        // Вставляем уникальный контекст для конкретного агента
        conn.execute(
            "INSERT INTO memory (context) VALUES (?1)",
            (format!("Это приватная память агента {}", agent_name),),
        ).await?;

        // Проверяем, что данные изолированы
        let mut rows = conn.query("SELECT context FROM memory", ()).await?;
        if let Some(row) = rows.next().await? {
            let context: String = row.get(0)?;
            println!("[{}] База создана: {}", agent_name, context);
        }
    }

    println!("\nМультитенантность работает: для каждого агента создана своя физическая база данных.");
    Ok(())
}