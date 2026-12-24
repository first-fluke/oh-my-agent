# TF Infra Agent: Self-Verification Checklist

Before handoff, check that the guardrails in `SKILL.md` that apply to the change hold, and the items below. Report what you could not verify as unverified, not as passed. Do not run a command only to tick an item: `SKILL.md` says when checks run.

- [ ] `terraform fmt` and `terraform validate` pass, when they were run
- [ ] Names come from a `locals` block and match the project's pattern
- [ ] `terraform.tfvars` and state files are not tracked by git
- [ ] Sensitive outputs are marked `sensitive = true`
- [ ] Encryption at rest is enabled for storage and databases
- [ ] Network boundaries are defined (security groups, firewall rules)
- [ ] Commitment discounts (Reserved Instances, Savings Plans) were considered for production
- [ ] Policy checks (OPA/Sentinel) pass and Checkov/Trivy are clean, when they were run
- [ ] Critical modules have `terraform test` or integration tests
