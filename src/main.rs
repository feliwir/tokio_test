async fn hello_world() {
    println!("Hello, thread: {:?}", std::thread::current().id());
    // Async sleep
    tokio::time::sleep(std::time::Duration::from_secs(1)).await;
    println!("Goodbye, thread: {:?}", std::thread::current().id());
}

fn main() {
    println!("Starting single-threaded runtime:");
    // Launch a single-threaded Tokio runtime
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    // Launch 16 tasks
    rt.block_on(async {
        let mut handles = Vec::new();
        for _ in 0..16 {
            handles.push(tokio::spawn(hello_world()));
        }
        for handle in handles {
            handle.await.unwrap();
        }
    });

    println!("Starting multi-threaded runtime:");
    // Launch a multi-threaded Tokio runtime
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .enable_all()
        .build()
        .unwrap();
    // Launch 16 tasks
    rt.block_on(async {
        let mut handles = Vec::new();
        for _ in 0..64 {
            handles.push(tokio::spawn(hello_world()));
        }
        for handle in handles {
            handle.await.unwrap();
        }
    });
}
