"""Generate a 32-byte cryptographically secure secret encoded using URL-safe Base64."""

import secrets


def main():
    print(secrets.token_urlsafe(32))


if __name__ == "__main__":
    main()
