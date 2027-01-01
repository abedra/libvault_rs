# Examples

You need Rust, Docker with Compose, and the
[Vault CLI](https://developer.hashicorp.com/vault/install).

The setup below changes the Vault server it is run against, so only use a
disposable one, such as the local server started here.

## Setup

Start the local Vault server (from the repository root). It runs in development
mode in the background and keeps nothing once it is removed:

```sh
docker compose -f docker/docker-compose.yml up -d
```

Set `VAULT_ADDR` and `VAULT_TOKEN`:

*nix
```sh
export VAULT_ADDR=http://localhost:8200
export VAULT_TOKEN=vault-plaintext-root-token
```

powershell
```powershell
$env:VAULT_ADDR="http://localhost:8200"
$env:VAULT_TOKEN="vault-plaintext-root-token"
```

Now set up your local Vault instance. Run these commands from the `examples`
directory, because the policy path is relative to it:

```sh
cd examples
vault auth enable approle
vault policy write example policies/example.hcl
vault write auth/approle/role/client policies="example"
vault secrets enable -version=1 -path=legacy kv
vault kv put legacy/hello foo=bar
vault kv put secret/hello foo=bar
```

Next, get your approle credentials:

```sh
vault read auth/approle/role/client/role-id
vault write -f auth/approle/role/client/secret-id
```

Finally, set the `ROLE_ID` and `SECRET_ID` environment variables:

*nix
```sh
export ROLE_ID=<role id>
export SECRET_ID=<secret id>
```

powershell
```powershell
$env:ROLE_ID="<role id>"
$env:SECRET_ID="<secret id>"
```

## Running the examples

From the `examples` directory or anywhere else in the repository, in the shell
where you set `ROLE_ID` and `SECRET_ID`:

```sh
cargo run --example key_value
cargo run --example sys
```

When you are done, stop and remove the server (from the repository root):

```sh
docker compose -f docker/docker-compose.yml down
```
