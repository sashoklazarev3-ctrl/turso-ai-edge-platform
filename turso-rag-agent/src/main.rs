use turso::Builder;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db = Builder::new_local("rag.db").build().await?;
    let conn = db.connect()?;

    // 1. Создаём таблицу для документов и их векторных эмбеддингов
    // Используем F32_BLOB(3) для 3-мерных векторов (для простоты примера)
    conn.execute(
        "CREATE TABLE IF NOT EXISTS knowledge_base (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            content TEXT NOT NULL,
            embedding F32_BLOB(3) NOT NULL
        )",
        (),
    ).await?;

    // 2. Вставляем "документы" и их эмбеддинги (сгенерированы вручную для примера)
    // В реальности здесь был бы вызов OpenAI Embeddings API
    let docs = vec![
        ("Rust — это язык системного программирования.", "[0.9, 0.1, 0.0]"),
        ("Python популярен в Data Science.", "[0.1, 0.9, 0.0]"),
        ("Turso — это распределённая SQLite.", "[0.8, 0.2, 0.1]"),
    ];

    for (content, embedding) in docs {
        conn.execute(
            "INSERT INTO knowledge_base (content, embedding) VALUES (?1, vector32(?2))",
            (content, embedding),
        ).await?;
    }
    println!("База знаний заполнена (3 документа с векторами).");

    // 3. Имитируем запрос пользователя: "Что такое Rust?" -> вектор [0.85, 0.15, 0.0]
    let query_vector = "[0.85, 0.15, 0.0]";
    println!("\nПоиск по запросу: 'Что такое Rust?' (вектор {})", query_vector);

    // 4. Выполняем векторный поиск (поиск ближайшего соседа по косинусному расстоянию)
    let mut rows = conn.query(
        "SELECT content, vector_distance_cos(embedding, vector32(?1)) AS distance 
         FROM knowledge_base 
         ORDER BY distance ASC 
         LIMIT 1",
        (query_vector,),
    ).await?;

    // 5. Выводим результат
    if let Some(row) = rows.next().await? {
        let content: String = row.get(0)?;
        let distance: f64 = row.get(1)?;
        println!("Найден наиболее релевантный документ:");
        println!("Текст: {}", content);
        println!("Косинусное расстояние: {:.4} (чем меньше, тем ближе)", distance);
    } else {
        println!("Ничего не найдено.");
    }

    Ok(())
}