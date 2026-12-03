# Threat Model
- **Assets:** API keys, cloud IAM configs, sandboxed agent credentials, insurance claims PII, candidate submissions.
- **Trust Boundaries:** Client/Agent -> Proxy/Sandbox/API -> Storage.
- **Mitigations:** Deterministic policy/math gates outside LLM prompts, strict tenant scoping (`org_id`), zero-secret egress brokering, `gitleaks` in CI.
