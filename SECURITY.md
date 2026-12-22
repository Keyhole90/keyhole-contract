# Security

## Reporting

Report vulnerabilities privately through GitHub's "Report a vulnerability"
button on this repository's Security tab. Do not open a public issue.

## Scope

- This contract stores only public grant metadata: ID, owner, commitment, expiry,
  and revocation. It never holds balances, openings, ciphertext, or private keys.
- Authorization is `Address::require_auth` on the stored owner for `grant` and
  `revoke`. Integrators must not treat a known grant ID alone as proof of control.
- Expiry and revocation constrain future cooperative disclosure. They do not
  erase plaintext an auditor already received.
- Deploy and test on testnet or local networks only while evaluating. Never
  commit deployment secrets.
