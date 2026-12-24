# Multi-Cloud Resource Examples

Detailed HCL examples for AWS, GCP, Azure, and Oracle Cloud.

## AWS Examples

### ECS Fargate Service
```hcl
resource "aws_ecs_service" "api" {
  name            = "${local.prefix}-api"
  cluster         = aws_ecs_cluster.main.id
  task_definition = aws_ecs_task_definition.api.arn
  desired_count   = var.api_min_instances
  launch_type     = "FARGATE"

  network_configuration {
    subnets          = aws_subnet.private[*].id
    security_groups  = [aws_security_group.api.id]
    assign_public_ip = false
  }

  load_balancer {
    target_group_arn = aws_lb_target_group.api.arn
    container_name   = "api"
    container_port   = 8000
  }
}
```

### OIDC for GitHub Actions
```hcl
# `thumbprint_list` is optional: AWS validates GitHub's OIDC IdP against its
# trusted root CA library.
resource "aws_iam_openid_connect_provider" "github" {
  url            = "https://token.actions.githubusercontent.com"
  client_id_list = ["sts.amazonaws.com"]
}

resource "aws_iam_role" "github_actions" {
  name = "${local.prefix}-github-actions"
  assume_role_policy = jsonencode({
    Version = "2012-10-17"
    Statement = [{
      Effect = "Allow"
      Principal = { Federated = aws_iam_openid_connect_provider.github.arn }
      Action = "sts:AssumeRoleWithWebIdentity"
      Condition = {
        StringEquals = {
          "token.actions.githubusercontent.com:aud" = "sts.amazonaws.com"
          "token.actions.githubusercontent.com:sub" = var.github_subject # a list allows more than one
        }
      }
    }]
  })
}

# The subject names one branch or one environment, never a wildcard:
#   repo:OWNER@OWNER_ID/REPO@REPO_ID:ref:refs/heads/main
#   repo:OWNER@OWNER_ID/REPO@REPO_ID:environment:production
# Repositories made, renamed or transferred after 2026-07-15 send these IDs
# (`gh api repos/OWNER/REPO --jq '.owner.id, .id'`). Older ones send
# repo:OWNER/REPO:... unless the immutable format was switched on.
variable "github_subject" { type = string }
```

### Secrets Manager
```hcl
data "aws_secretsmanager_secret_version" "db_password" {
  secret_id = "${local.prefix}/db-password"
}
```

## GCP Examples

### Cloud Run Service
```hcl
resource "google_cloud_run_v2_service" "api" {
  name     = "${local.prefix}-api"
  location = var.region
  project  = var.project_id

  template {
    service_account = google_service_account.api.email
    
    scaling {
      min_instances = var.api_min_instances
      max_instances = var.api_max_instances
    }

    containers {
      image = "${var.region}-docker.pkg.dev/${var.project_id}/${local.prefix}/api:${var.image_tag}"
      
      resources {
        limits = { cpu = "2", memory = "1Gi" }
        cpu_idle = true
      }

      ports { container_port = 8000 }
    }

    vpc_access { # Direct VPC egress: no connector
      network_interfaces {
        network    = google_compute_network.main.id
        subnetwork = google_compute_subnetwork.main.id
      }
      egress = "ALL_TRAFFIC"
    }
  }
}
```

### Workload Identity Federation
```hcl
resource "google_iam_workload_identity_pool" "github" {
  workload_identity_pool_id = "github-pool"
  display_name              = "GitHub Actions Pool"
}

resource "google_iam_workload_identity_pool_provider" "github" {
  workload_identity_pool_id          = google_iam_workload_identity_pool.github.workload_identity_pool_id
  workload_identity_pool_provider_id = "github-provider"
  
  attribute_mapping = {
    "google.subject"       = "assertion.sub"
    "attribute.repository" = "assertion.repository"
  }

  # GitHub has a shared issuer: restrict tokens to your organization and to one
  # branch or environment of one repository (`github_subject`, see the AWS example).
  attribute_condition = "assertion.repository_owner == '${var.github_org}' && assertion.sub == '${var.github_subject}'"
  oidc {
    issuer_uri = "https://token.actions.githubusercontent.com"
  }
}
```

### Secret Manager
```hcl
data "google_secret_manager_secret_version" "db_password" {
  secret  = "db-password"
  version = "latest"
}
```

## Azure Examples

### Container Apps
```hcl
resource "azurerm_container_app" "api" {
  name                         = "${local.prefix}-api"
  container_app_environment_id = azurerm_container_app_environment.main.id
  resource_group_name          = azurerm_resource_group.main.name
  revision_mode                = "Single"

  # Key Vault reference: the secret value never appears in HCL or state.
  secret {
    name                = "database-url"
    key_vault_secret_id = azurerm_key_vault_secret.database_url.versionless_id
    identity            = azurerm_user_assigned_identity.api.id
  }

  template {
    min_replicas = var.api_min_instances
    max_replicas = var.api_max_instances

    container {
      name   = "api"
      image  = "${azurerm_container_registry.main.login_server}/${local.prefix}/api:${var.image_tag}"
      cpu    = 1.0
      memory = "2Gi"

      env {
        name        = "DATABASE_URL"
        secret_name = "database-url"
      }
    }
  }
}
```

### Federated Credentials
```hcl
# azuread provider >= 3.0: `application_object_id` was removed; use the
# application's resource ID via `application_id`.
resource "azuread_application_federated_identity_credential" "github" {
  application_id = azuread_application.github.id
  display_name   = "github-actions"
  description    = "GitHub Actions OIDC"
  audiences      = ["api://AzureADTokenExchange"]
  issuer         = "https://token.actions.githubusercontent.com"
  subject        = var.github_subject # exact match, see the AWS example for the formats
}
```

### Key Vault
```hcl
data "azurerm_key_vault_secret" "db_password" {
  name         = "db-password"
  key_vault_id = azurerm_key_vault.main.id
}
```

## Oracle Cloud Examples

### Container Instances
```hcl
resource "oci_container_instances_container_instance" "api" {
  compartment_id = var.compartment_id
  display_name   = "${local.prefix}-api"
  
  containers {
    image_url = "ocir.${var.region}.oci.oraclecloud.com/${oci_artifacts_container_repository.api.namespace}/${oci_artifacts_container_repository.api.display_name}:${var.image_tag}"
    display_name = "api"
    
    # Non-secret configuration only: these values are stored in state and
    # readable on the instance. The workload fetches the credential from OCI
    # Vault at startup through its resource principal.
    environment_variables = {
      "DATABASE_SECRET_OCID" = oci_vault_secret.db_password.id
    }
  }
}
```

### Vault
```hcl
data "oci_secrets_secretbundle" "db_password" {
  secret_id = oci_vault_secret.db_password.id
}
```

## Secrets and Terraform State

The secret data-source reads above keep credentials out of `.tf` files, but the
fetched values still persist in plaintext in the plan artifact and state file.
Always treat state as sensitive (encrypted backend, restricted access), and on
newer Terraform prefer patterns that never touch state:

- **Terraform >= 1.10**: `ephemeral` resources/variables — read secrets without
  persisting them to plan or state.
- **Terraform >= 1.11**: write-only arguments (`*_wo` + `*_wo_version`) — pass
  secrets into managed resources without storing them in state.

```hcl
# Terraform >= 1.11 example: password never lands in state
ephemeral "aws_secretsmanager_secret_version" "db_password" {
  secret_id = "${local.prefix}/db-password"
}

resource "aws_db_instance" "main" {
  # ...
  password_wo         = ephemeral.aws_secretsmanager_secret_version.db_password.secret_string
  password_wo_version = 1 # bump to rotate
}
```

Provider support for write-only arguments varies by resource; fall back to the
data-source pattern plus state hygiene when unavailable.
