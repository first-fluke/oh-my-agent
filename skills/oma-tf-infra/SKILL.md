---
name: oma-tf-infra
description: Create or review Terraform infrastructure and plans. Use for cloud
  resources, IAM, networking, state management, and infrastructure changes.
---

# Terraform infrastructure

Write, review, and repair Terraform for any cloud: compute, databases, storage, networking, CDN, queues, IAM and CI login, state, drift, and cost. OpenTofu works in place of the Terraform CLI.
Nothing is applied or destroyed without the user's explicit authorization.

## Steps

1. Find the provider before you write any HCL: the `provider` blocks and the prefixes of the resources (`aws_*`, `google_*`, `azurerm_*`, `oci_*`). Then the environment, the state backend, the module boundaries, and the risk, and whether this is design, implementation, review, plan analysis, or repair.
2. Read the HCL, the modules, the state and backend configuration, the CI login, and any plan output. Local or unprotected state comes first: propose a remote backend.
3. Write or review as `resources/execution-protocol.md` says (names, file layout, module interfaces, environments). The table below names the same resource in another cloud.
4. Before an apply that was asked for, or when the user or the active workflow asks for checks, run these, then the scanners that are installed. `terraform init` and `terraform plan` reach the cloud APIs and the state backend with real credentials.
   ```bash
   terraform init            # before validate and plan; -backend=false for static checks only
   terraform fmt -recursive
   terraform validate
   terraform plan -out=tfplan
   checkov -d .
   trivy config .            # successor of tfsec
   ```
   In every other case, report the checks as not run.
5. Compare the plan, when there is one, with the intended change and any drift. A destructive change in it stops the work until the user has reviewed it.
6. Go through `resources/checklist.md`. Report the diff, the plan risk, which checks ran and which did not, the risks around state, secrets, drift, and cost, and the next steps for the apply.

## Guardrails

- State lives in a remote backend (S3, GCS, Azure Blob) with versioning, encryption, and locking. On S3 that is `use_lockfile = true`; locking through a DynamoDB table is deprecated.
- CI signs in with OIDC or an IAM role, not with a long-lived key.
- IAM policies grant the least that works.
- No password, API key, or token in a `.tf` file: use the secret manager of the provider. A value from a secret data source still ends up in plan and state, so treat state as sensitive, and prefer ephemeral resources (Terraform 1.10 or later) or write-only arguments (1.11 or later) where the provider has them.
- Every resource that can be tagged has the tags or labels Environment, Project, Owner, and CostCenter.
- Modules are small, composable, and have a clear interface. Sizes follow the environment: smaller for dev and staging, full for production.
- Pin the version of every provider and module. Prefer `for_each` to `count`, and never use `count` with computed values.
- `terraform validate`, `terraform fmt`, and `terraform plan` come before every apply. In CI, OPA or Sentinel and a security scan (Checkov, Trivy) come before it too.
- Never use `auto-approve` in production, and never run `terraform destroy` without a confirmation and a backup. A production apply needs a confirmation too, and notes on backup and rollback.
- Never skip drift detection in production, and act on the deprecation warnings of a provider.
- Look at a cost estimate before an apply (Infracost when available), and use lifecycle policies and autoscaling schedules.
- AI systems: document the controls for IAM, logging, encryption, monitoring, and retention, and prefer private connectivity. Stay with infrastructure controls, and say when policy or process work belongs elsewhere.
- Continuity: document backup, failover, dependencies, and a tested restore with its RTO and RPO. A backup alone is not enough.
- Architecture documents name stakeholders, concerns, views, interfaces, constraints, and decisions, so that people understand the system. They are no compliance checkbox.

## The same resource in another cloud

| Concept | AWS | GCP | Azure | Oracle (OCI) |
|---------|-----|-----|-------|--------------|
| Container platform | ECS Fargate | Cloud Run | Container Apps | Container Instances |
| Managed Kubernetes | EKS | GKE | AKS | OKE |
| Managed database | RDS | Cloud SQL | Azure SQL | Autonomous DB |
| Cache, in-memory | ElastiCache | Memorystore | Azure Managed Redis | OCI Cache |
| Object storage | S3 | GCS | Blob Storage | Object Storage |
| Queue, messaging | SQS/SNS | Pub/Sub | Service Bus | OCI Streaming |
| Task queue | N/A | Cloud Tasks | Queue Storage | OCI Queue |
| CDN | CloudFront | Cloud CDN | Front Door | OCI CDN |
| Load balancer | ALB/NLB | Cloud Load Balancing | Load Balancer | OCI Load Balancer |
| IAM role | IAM Role | Service Account | Managed Identity | Dynamic Group |
| Secrets | Secrets Manager | Secret Manager | Key Vault | OCI Vault |
| Private network | VPC | VPC | Virtual Network | VCN |
| Serverless function | Lambda | Cloud Run functions | Functions | OCI Functions |

## When it fails

- No credentials: deliver a static review or code changes only, and say so.
- The plan cannot run: name the provider, backend, or credential that is missing.
- A policy or security scan fails: fix it, or report the exact remedy.
- Locks, imports, permissions, version conflicts, drift, module sources: `resources/error-playbook.md`.

## When it is needed

- `resources/multi-cloud-examples.md`: HCL for compute, OIDC, or secret resources. `resources/examples.md`: finished tasks, a plan review among them.
- `resources/cost-optimization.md`: sizing, commitments, Spot, or a cost review.
- `resources/policy-testing-examples.md`: policy enforcement, `terraform test`, Terratest, or their place in CI.
- `resources/iso-42001-infra.md`: AI systems (ISO/IEC 42001), continuity (ISO 22301), or architecture documents (ISO/IEC/IEEE 42010).
- `references/_shared/core/clarification-protocol.md`: a missing answer changes the result.
- `references/_shared/conditional/experiments.md`: the same failure happened before, or a retrospective was asked for.
- `references/_shared/core/context-loading.md`: which of these to load.

## Hand over

- Schema design and query tuning: `oma-db`. API code: `oma-backend`.
- CI/CD pipelines that are not infrastructure: `oma-dev-workflow`.
- A security or compliance audit: `oma-qa`.
- Collector topology, transport tuning, release metadata: `../oma-observability/SKILL.md` §Integrations.