use navxdb::{StoreError, VectorStore};

#[test]
fn insert_get_delete() {
    let mut store = VectorStore::new(3).unwrap();
    assert!(store.is_empty());
    store.insert("python", vec![0.8, 0.2, 0.5]).unwrap();
    assert_eq!(store.len(), 1);
    assert_eq!(store.get("python"), Some(&[0.8, 0.2, 0.5][..]));
    assert_eq!(store.get("missing"), None);
    assert_eq!(store.delete("python"), Some(vec![0.8, 0.2, 0.5]));
    assert_eq!(store.delete("python"), None);
    assert!(store.is_empty());
}

#[test]
fn rejects_zero_dimension() {
    assert_eq!(VectorStore::new(0).unwrap_err(), StoreError::ZeroDimension);
}

#[test]
fn rejects_wrong_dimension() {
    let mut store = VectorStore::new(3).unwrap();
    assert_eq!(
        store.insert("bad", vec![1.0, 2.0]),
        Err(StoreError::DimensionMismatch { expected: 3, actual: 2 })
    );
    assert!(store.is_empty());
}

#[test]
fn rejects_non_finite_values() {
    let mut store = VectorStore::new(2).unwrap();
    for invalid in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert_eq!(
            store.insert("bad", vec![1.0, invalid]),
            Err(StoreError::NonFiniteValue)
        );
    }
    assert!(store.is_empty());
}

#[test]
fn duplicate_id_does_not_replace_original() {
    let mut store = VectorStore::new(2).unwrap();
    store.insert("a", vec![1.0, 2.0]).unwrap();
    assert_eq!(
        store.insert("a", vec![3.0, 4.0]),
        Err(StoreError::DuplicateId)
    );
    assert_eq!(store.get("a"), Some(&[1.0, 2.0][..]));
    assert_eq!(store.len(), 1);
}
