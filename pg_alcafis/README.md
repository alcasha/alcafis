# pg_alcafis

PostgreSQL extension for **alcafis**, providing SQL functions for fingerprint minutiae extraction, template conversion, and 1:1 / 1:N / N:N fingerprint matching inside PostgreSQL.

---

## Requirements

- **PostgreSQL 16** (the archive must match your server's PostgreSQL major version, e.g., `pg16`, and CPU architecture, `amd64` or `arm64`)
- `pg_config` available in your `PATH` (or know the full path to your PostgreSQL installation's `pg_config`, such as `/usr/pgsql-16/bin/pg_config` on RHEL/AlmaLinux or `/usr/lib/postgresql/16/bin/pg_config` on Debian/Ubuntu)
- Superuser privileges (or appropriate extension installation privileges) on the target PostgreSQL database

---

## Archive Contents

Each `pg_alcafis-pg16-<distro>-linux-<arch>.tar.gz` release archive contains:

```text
pg_alcafis-pg16-<distro>-linux-<arch>/
├── lib/
│   └── pg_alcafis.so
├── share/
│   └── extension/
│       ├── pg_alcafis.control
│       └── pg_alcafis--0.1.0.sql
├── LICENSE
├── README.md
└── THIRD_PARTY_LICENSES.md
```

---

## Installation

1. **Extract the release archive:**

   ```bash
   tar -xzf pg_alcafis-pg16-<distro>-linux-<arch>.tar.gz
   cd pg_alcafis-pg16-<distro>-linux-<arch>
   ```

2. **Resolve your PostgreSQL extension directories using `pg_config`:**

   ```bash
   PG_CONFIG="$(command -v pg_config)"
   # Or specify explicitly if pg_config is not on PATH, e.g.:
   # PG_CONFIG="/usr/pgsql-16/bin/pg_config"

   PKGLIBDIR="$("${PG_CONFIG}" --pkglibdir)"
   SHAREDIR="$("${PG_CONFIG}" --sharedir)"
   ```

3. **Copy the shared library and extension files into PostgreSQL:**

   ```bash
   sudo install -m 0755 lib/pg_alcafis.so "${PKGLIBDIR}/"
   sudo install -m 0644 share/extension/pg_alcafis.control share/extension/pg_alcafis--*.sql "${SHAREDIR}/extension/"
   ```

   *(No PostgreSQL server restart is required before running `CREATE EXTENSION`.)*

---

## Enabling & Verifying the Extension

1. **Connect to your target database and create the extension:**

   ```sql
   CREATE EXTENSION pg_alcafis;
   ```

2. **Verify that the extension and its SQL functions are installed:**

   ```sql
   \dx pg_alcafis
   \df *alcafis*
   ```

---

## Upgrading & Uninstalling

### Upgrade to a Newer Version

1. Replace `lib/pg_alcafis.so` and copy the updated `.control` and `.sql` files into `${PKGLIBDIR}` and `${SHAREDIR}/extension/`.
2. Run in your database:

   ```sql
   ALTER EXTENSION pg_alcafis UPDATE;
   ```

### Uninstall

1. Drop the extension from the database:

   ```sql
   DROP EXTENSION pg_alcafis;
   ```

2. Remove the installed files from the server:

   ```bash
   sudo rm -f "${PKGLIBDIR}/pg_alcafis.so"
   sudo rm -f "${SHAREDIR}/extension/pg_alcafis.control" "${SHAREDIR}/extension/pg_alcafis--"*".sql"
   ```

---

## Troubleshooting

- **`ERROR: could not open extension control file ".../pg_alcafis.control"`**  
  Confirm you copied the files using the `pg_config` belonging to the running PostgreSQL instance, not another PostgreSQL version on the machine.
- **`ERROR: incompatible library ".../pg_alcafis.so": version mismatch`**  
  The archive's PostgreSQL major version (`pg16`) does not match your running PostgreSQL server version. Use a build compiled against the matching PostgreSQL major version.
- **`GLIBC_2.xx not found` when loading `pg_alcafis.so`**  
  Use the archive built for your OS baseline (for example, the RHEL/AlmaLinux 8 build for EL8+ systems, or the matching Ubuntu build for Ubuntu hosts).
