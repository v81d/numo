# Database Setup

To host the Django project, you must run a MySQL or MariaDB database server. Please follow the instructions below to set up a MariaDB server.

> [!IMPORTANT]
> The production database setup instructions are not added yet because the project is not complete. Please stay tuned!

## Development-Only MariaDB Server

This section is applicable only for development. For security and maintenance reasons, do not follow these instructions in production.
To create and initialize a MariaDB server for development purposes, follow the steps below carefully in order.

First, make sure your working directory is `admin/`.

### Entering the Nix Development Shell

The Nix flake already provides a shell hook to create the MariaDB instance in `.dev/mariadb`.

Make sure you have the [Nix package manager](https://nixos.org) (available on macOS and Linux, including WSL2 for Windows) installed. Then:

```bash
nix develop
```

Verify that no errors appeared and the `.dev/mariadb` folder was created in the project directory.

### Initializing the Database

Now, you must create and initialize the database in the newly created MariaDB instance.

1. Enter the MariaDB monitor:

```bash
mariadb --socket="$MYSQL_SOCKET" -u root
```

You should now be inside the shell.

2. Execute the command:

```sql
CREATE DATABASE numo
    CHARACTER SET utf8mb4
    COLLATE utf8mb4_unicode_ci;
```

You can now exit the shell with the `exit` command.

### Updating the Environment

After setting up the MariaDB server, create `.env` at the project root:

```bash
touch .env
```

Then, define the following environment variables:

```
DB_NAME=numo
DB_USER=root
DB_PASSWORD=
DB_HOST=127.0.0.1
DB_PORT=3307
```

Finally, migrate the server to allow Django to automatically create the necessary tables:

```bash
uv run manage.py migrate
```

> [!CAUTION]
> Do NOT use this setup in production. It is insecure and will leave your database vulnerable to attacks. It should ONLY be used for LOCAL development.

### Stopping the Database

Whenever you are finished, run this command to stop the database:

```bash
mariadb-admin --socket="$MYSQL_SOCKET" -u root shutdown
```
