use laravel::config::app::Environment;

/// Whether commands that create or delete bulk synthetic data may run against this environment.
///
/// `APP_ENV` is the single source of truth so a production shell cannot bypass the check with
/// `--force`. Staging is denied too: it mirrors production data and is not a sandbox.
pub fn allows_bulk_writes(env: &Environment) -> bool {
    env.is_local() || matches!(env, Environment::Testing)
}
