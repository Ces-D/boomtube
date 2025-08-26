#!/bin/bash

REGION="us-east-1"
AWS_PATH="/boomtube"
TAGS="Key=project,Value=boomtube,Key=owner,Value=CesarDiaz"
BOOMTUBE_ASSUMED_ROLE_NAME="boomtube_manager"

## Example: ROLE_PRINCIPAL=asdfadsf bash ./assets/aws.sh fill_json_template ./assets/boomtube_manager_role_policy.json "ROLE_PRINCIPAL"
fill_json_template() {
  local template="$1"
  local vars_list="${2:-}" # optional: "VAR1,VAR2,VAR3"

  if [[ -z "$template" || ! -f "$template" ]]; then
    echo "Usage: fill_json_template TEMPLATE.json.tpl [VAR1,VAR2,...]" >&2
    return 1
  fi

  if ! command -v envsubst >/dev/null 2>&1; then
    echo "ERROR: envsubst not found (install gettext)." >&2
    return 2
  fi

  if [[ -n "$vars_list" ]]; then
    IFS=',' read -ra names <<<"$vars_list"
    local filter=""
    for v in "${names[@]}"; do
      filter+="\$$v "
    done
    filter="${filter% }" # trim trailing space
    envsubst "$filter" <"$template"
  else
    envsubst <"$template"
  fi
}

function create_boomtube_role() {
  local description="Project boomtube manager role. Assumed role contains the permissions to run the various actions of the application."
  aws iam create-role \
    --role-name "${BOOMTUBE_ASSUMED_ROLE_NAME}" --description "${description}" \
    --cli-input-json $(fill_json_template "./boomtube_manager_role_policy.json" "ROLE_PRINCIPAL") \
    --region "${REGION}" --path "${AWS_PATH}" --tags "${TAGS}"
}

function create_boomtube_managed_policy() {
  local policy_name="boomtube_managed_policy"
  local description="Project boomtube application managed policy. Policy permissions include"
  aws iam create-policy \
    --policy-name "${policy_name}" --description "${description}" \
    --cli-input-json $(fill_json_template "./boomtube_managed_policy.json" "BUCKET_REGION") \
    --region "${REGION}" --path "${AWS_PATH}" --tags "${TAGS}"
}

function list_boomtube_managed_policy_versions() {
  local policy_arn="$1"
  aws iam list-policy-version --policy-arn "${policy_arn}"
}

function update_boomtube_managed_policy() {
  local policy_arn="$1"
  aws iam create-policy-version \
    --policy-arn "${policy_arn}" \
    --policy-document "./boomtube_managed_policy.json" \
    --set-as-default
}

function attach_policy_to_role() {
  local policy_arn="$1"
  aws iam attach-role-policy \
    --role-name "${BOOMTUBE_ASSUMED_ROLE_NAME}" \
    --policy-arn "${policy_arn}"
}

"$@"
