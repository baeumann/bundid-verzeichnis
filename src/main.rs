//! Run with `cargo run --release`, then open the address it prints.
//! Settings are environment variables: NYX_HOST, NYX_PORT, NYX_TLS_CERT and NYX_TLS_KEY (see the Nyx README).

fn main() -> std::io::Result<()> {
    bundid_verzeichnis::app().run()
}
