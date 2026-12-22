# Threat model

## What this project does and where untrusted input enters

`goauth` obtains Google Cloud access tokens for a service account. It loads the
service account's JSON key, builds the claims, signs them with `smpl_jwt`, posts
the result to the token endpoint, and can cache and refresh the token it gets.

Treat the token endpoint's HTTP response as adversarial: status, headers, body,
and every field of the JSON, including `expires_in`.

Treat these as trusted: the calling application, the service account file, and
the `token_uri` in it or the URL passed by the caller. Being trusted does not make
a value safe to disclose. The private key and tokens must still not leak.

## Components that matter most

1. Confidentiality of the private key, the signed assertion and the access token.
   They must not reach formatted output, logs, error values, or a host other than
   the token endpoint. See `src/credentials.rs`, `src/auth.rs` and `src/lib.rs`.
2. `TokenFetcher` in `src/fetcher.rs`, which long-running services share between
   threads. It must not return an expired token as valid, deadlock, panic on a
   server response, or stay broken after one failed refresh.
3. Claims in `src/auth.rs`: scope, audience, issue time and expiry must be what
   the caller asked for, including at arithmetic limits.
4. Error handling: a failed or malformed response must not be treated as a token.

`src/scopes.rs` maps names to URLs. A scope that maps to broader access than its
name says is a finding.

## How to exercise it

The checkout is at `/src`. `Cargo.lock` was generated while the image was built,
and all dependencies are available offline.

`cargo test` runs the suite. The `TokenFetcher` tests show how to stand in for the
token endpoint with a loopback mock server. One unit test and one doctest try to
reach Google and pass whether or not they succeed.

## How we rate severity

- Critical: a remote party obtains the private key, or a usable token, in a
  default configuration.
- High: the private key or a token disclosed to an unintended host, or to logs or
  errors in normal use; a token requested with broader scope than the caller
  asked for.
- Medium: a panic, hang, lasting failure or disproportionate resource use
  triggered by a token endpoint response; an expired token returned as valid.
- Low: hardening gaps, misleading errors, and problems only trusted application
  code can trigger.

## Anything to leave alone

- `random_rsa_for_testing` and `dummy_credentials_file_for_tests.json`. They are
  throwaway test fixtures that grant access to nothing.
- Advisories in dependencies, unless this crate's own code makes one reachable.
- The `Dockerfile` in the repository root. It is an old build image that is no
  longer used.
