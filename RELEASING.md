# Releasing

Pushing a `vX.Y.Z` tag runs [`.github/workflows/release.yml`](.github/workflows/release.yml), which:

1. checks that the tag matches `version` in `Cargo.toml`;
2. runs all the CI checks from `tests.yml`;
3. publishes the crate to [crates.io](https://crates.io/crates/libvault_rs);
4. creates a GitHub release with generated notes.

A tag that does not match the version, or a failing check, publishes nothing.
Publishing uses [crates.io trusted publishing](https://crates.io/docs/trusted-publishing),
so no crates.io token is stored in the repository.

## One-time setup

The repository owner must do this before the first release.

1. On crates.io, open the settings of `libvault_rs` and add a trusted publisher:

   | Field             | Value         |
   |-------------------|---------------|
   | Repository owner  | `abedra`      |
   | Repository name   | `libvault_rs` |
   | Workflow filename | `release.yml` |
   | Environment       | `release`     |

2. On GitHub, under Settings > Environments, create the `release` environment.
   To approve each publish by hand, add required reviewers to it.
3. On GitHub, enable Dependabot alerts and Dependabot security updates.

## Each release

1. In a pull request, set the new `version` in `Cargo.toml` and in the usage
   line in `README.md` (`libvault_rs = "X.Y.Z"`).
2. Merge it to `master`.
3. Tag the merged commit and push the tag:

   ```sh
   git switch master
   git pull --ff-only
   git tag vX.Y.Z
   git push origin vX.Y.Z
   ```

The next release should be **0.1.0**, because the TLS backend (now rustls) and
the minimum Rust version (now 1.85) changed since 0.0.5.

## Recovery

A published version cannot be overwritten or published again. `cargo yank`
stops new projects from selecting a broken version; fix it with a new version.

- **The GitHub release step fails after publishing:** rerun only that job
  (`github-release`). Do not rerun all jobs, because publishing the same version
  again fails.
- **The publish job fails:** first check crates.io for the version. If it is
  there (the upload worked and a later part of the job failed), do not rerun the
  job; create the GitHub release by hand:

  ```sh
  gh release create vX.Y.Z --generate-notes --verify-tag
  ```

- **Something fails before publishing:** nothing was published. For a temporary
  failure, rerun the failed jobs. If the code, the version or the workflow needs
  a fix, merge the fix, then delete the tag and push it again on the new commit:

  ```sh
  git push origin :refs/tags/vX.Y.Z
  git tag -d vX.Y.Z
  ```
