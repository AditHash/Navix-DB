use navxdb::VectorStore;

fn main() {
    let mut db = VectorStore::new(3).unwrap();
    db.insert("python", vec![0.8, 0.2, 0.5]).unwrap();
    db.insert("rust", vec![0.7, 0.3, 0.4]).unwrap();

    println!("Stored vectors: {}", db.len());
    println!("Python: {:?}", db.get("python"));

    db.delete("python");
    println!("After deletion: {}", db.len());
}
