# TF Infra Agent: Examples

## Example 1: GCP Cloud Run Service with Cloud SQL

**Input:** "Deploy an API service on Cloud Run and connect it to Cloud SQL PostgreSQL"

**Output:**
- Files created: `compute.tf`, `database.tf`, `networking.tf`, `iam.tf`, `outputs.tf`
- Cloud provider: GCP (detected from existing `provider "google"`)
- Resources: Cloud Run service, Cloud SQL PostgreSQL, service account
- Key decisions:
  - Private address for Cloud SQL, reached through Direct VPC egress (no connector)
  - Dedicated service account with minimal permissions
  - No proxy sidecar; without a private address, the built-in Cloud SQL connection of Cloud Run is enough
  - Environment-based sizing with `edition = "ENTERPRISE"`: `db-f1-micro` (dev) vs `db-custom-4-16384` (prod)

## Example 2: AWS ECS Fargate with GitHub OIDC

**Input:** "Set up OIDC so GitHub Actions can deploy to ECS Fargate"

**Output:**
- Files created: `cicd-auth.tf`, `iam.tf`
- Cloud provider: AWS (detected from existing `aws_*` resources)
- Resources: OIDC provider, IAM role with trust policy, ECR/ECS permissions
- Key decisions:
  - Trust policy scoped to specific repo and branch
  - Permissions limited to ECR push + ECS task update only
  - No long-lived access keys

## Example 3: Terraform Plan Review

**Input:** "Review this terraform plan output"

**Output:**
- Summary: 3 to add, 1 to change, 1 to destroy
- Risk: HIGH; `aws_db_instance` will be destroyed and recreated (`storage_encrypted` was switched on)
- Recommendation: keep `lifecycle { prevent_destroy = true }`; copy a snapshot with encryption and restore the new database from it
- Checklist: backup verified, maintenance window set, rollback plan documented
