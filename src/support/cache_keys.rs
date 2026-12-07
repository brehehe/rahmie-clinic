pub fn scoped_key(env: &str, scope: &str, parts: &[&str]) -> String {
    let mut segments = Vec::with_capacity(3 + parts.len());
    segments.push("rahmie");
    segments.push(env);
    segments.push(scope);
    segments.extend_from_slice(parts);

    segments.join(":")
}

pub fn branch_cache_key(env: &str, company_id: &str, branch_id: &str, resource: &str) -> String {
    scoped_key(env, "cache", &[company_id, branch_id, resource])
}

pub fn lock_key(env: &str, resource: &str, id: &str) -> String {
    scoped_key(env, "lock", &[resource, id])
}
