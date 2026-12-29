/**
 * Supabase + node-pg (v8+): sslmode=require in the URL is treated like verify-full and can
 * fail in CI with SELF_SIGNED_CERT_IN_CHAIN. libpq-compat mode matches Supabase pooler behavior.
 */
function isLocalDb(connectionString) {
  return /localhost|127\.0\.0\.1/.test(connectionString);
}

function deriveDirectUrl(databaseUrl) {
  try {
    const x = new URL(databaseUrl);
    if (x.port === '6543') x.port = '5432';
    x.searchParams.delete('pgbouncer');
    x.searchParams.delete('connection_limit');
    return x.toString();
  } catch {
    return databaseUrl;
  }
}

function withRemotePgSsl(connectionString) {
  if (!connectionString || isLocalDb(connectionString)) {
    return connectionString;
  }
  try {
    const x = new URL(connectionString);
    if (!x.searchParams.has('uselibpqcompat')) {
      x.searchParams.set('uselibpqcompat', 'true');
    }
    if (!x.searchParams.has('sslmode')) {
      x.searchParams.set('sslmode', 'require');
    }
    return x.toString();
  } catch {
    return connectionString;
  }
}

/** Normalize DATABASE_URL and DIRECT_URL on process.env (in place). */
function applyToProcessEnv() {
  if (!process.env.DATABASE_URL) return;
  process.env.DATABASE_URL = withRemotePgSsl(process.env.DATABASE_URL);
  if (!process.env.DIRECT_URL) {
    process.env.DIRECT_URL = deriveDirectUrl(process.env.DATABASE_URL);
  }
  process.env.DIRECT_URL = withRemotePgSsl(process.env.DIRECT_URL);
}

module.exports = {
  applyToProcessEnv,
  deriveDirectUrl,
  withRemotePgSsl,
};