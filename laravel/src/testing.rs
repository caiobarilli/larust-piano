use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    let env_defaults = [
        ("APP_ENV", "testing"),
        ("APP_DEBUG", "true"),
        ("BCRYPT_ROUNDS", "4"),
        ("BROADCAST_CONNECTION", "discard"),
        ("CACHE_STORE", "memory"),
        ("FEATURE_STORE", "memory"),
        ("INERTIA_SSR", "false"),
        ("MAIL_MAILER", "log"),
        ("OTEL_SDK_DISABLED", "true"),
        ("QUEUE_CONNECTION", "sync"),
        ("SEARCH_ENGINE", "database"),
        ("SESSION_DRIVER", "memory"),
        ("SMS_SENDER", "log"),
        ("WORKFLOW_STORE", "memory"),
    ];
    let mut builder = crate::configure().for_testing(env!("CARGO_MANIFEST_DIR"));
    builder = builder.with_envs(env_defaults);

    let has_db_url = std::env::var_os("DATABASE_URL").is_some();
    let has_db_conn = std::env::var_os("DB_CONNECTION").is_some();
    if !has_db_url && !has_db_conn {
        let sqlite_url = "sqlite://storage/app/testing.sqlite?mode=rwc";
        builder = builder.with_envs([("DB_CONNECTION", "sqlite"), ("DATABASE_URL", sqlite_url)]);
    }

    builder.refresh_database()
}
