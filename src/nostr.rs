pub static POOL: std::sync::LazyLock<ritual::Pool> =
    std::sync::LazyLock::new(|| ritual::Pool::new());
