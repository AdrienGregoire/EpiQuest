/*
 ** EPITECH PROJECT, 2026
 ** build.rs
 ** File description:
 ** rebuilds the crate when a migration is added, as sqlx::migrate! embeds them
 */

fn main() {
    println!("cargo:rerun-if-changed=../api/migrations");
}
