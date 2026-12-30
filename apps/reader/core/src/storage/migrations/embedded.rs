pub(super) mod metadata {
    refinery::embed_migrations!("src/storage/migrations/metadata");
}

pub(super) mod account {
    refinery::embed_migrations!("src/storage/migrations/account");
}
