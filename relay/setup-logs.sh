#!/bin/sh
# Sets up the audit trail of the relay's data, once. Run it after setup-email.sh and setup-attachments.sh, whose tables
# and bucket it covers:
# - the relay's own log is kept for LOG_DAYS days (90 by default, one of the periods CloudWatch takes);
# - a private bucket, fm-lens-audit-<account> (LOG_BUCKET), keeps every file written to it for LOG_DAYS days with S3
#   Object Lock, then drops it. LOCK_MODE is GOVERNANCE by default: only someone given s3:BypassGovernanceRetention can
#   delete a file sooner. With COMPLIANCE nobody can, the account's owner included, and that cannot be taken back.
#   Object Lock cannot be turned off again on a bucket either way;
# - a CloudTrail trail, fm-lens-audit, writes to that bucket, with signed digests: changes to the account's setup in
#   every region, every use of the relay's tables, and every write to its report files. The relay's own use is left
#   out, as an entry can name the email address it was about;
# - the relay's role is kept to what the relay does, whatever its other policies allow. A relay that needs a new
#   permission needs it here too;
# - the tables cannot be deleted until their deletion protection is taken off.
# Run it with AWS_PROFILE and AWS_REGION set for the relay's account and region. Running it again changes nothing that
# is already set.
set -eu
function=fm-lens-report-relay
trail=fm-lens-audit
region="${AWS_REGION:?set AWS_REGION}"
days="${LOG_DAYS:-90}"
mode="${LOCK_MODE:-GOVERNANCE}"
case "$mode" in
  GOVERNANCE | COMPLIANCE) ;;
  *) echo "LOCK_MODE is GOVERNANCE or COMPLIANCE, not $mode." >&2 && exit 1 ;;
esac
account="$(aws sts get-caller-identity --query Account --output text)"
bucket="${LOG_BUCKET:-fm-lens-audit-$account}"
dir="$(mktemp -d)"
trap 'rm -r "$dir"' EXIT

# What the relay uses, from its own environment, with the names it falls back on; only these variables are read.
setting() {
  value="$(aws lambda get-function-configuration --function-name "$function" \
    --query "Environment.Variables.$1" --output text)"
  if [ "$value" = None ]; then echo "$2"; else echo "$value"; fi
}
subscribers="$(setting SUBSCRIBERS_TABLE fm-lens-subscribers)"
limits="$(setting LIMIT_TABLE fm-lens-report-relay)"
uploads="$(setting UPLOAD_BUCKET "fm-lens-report-files-$account")"
role="$(aws lambda get-function-configuration --function-name "$function" --query Role --output text)"
role="${role##*/}"
tables="arn:aws:dynamodb:$region:$account:table"

# The relay's own log. First, as CloudWatch turns down a period it does not take before anything is locked for it.
group="/aws/lambda/$function"
if [ -z "$(aws logs describe-log-groups --log-group-name-prefix "$group" \
  --query "logGroups[?logGroupName=='$group'].logGroupName" --output text)" ]; then
  aws logs create-log-group --log-group-name "$group"
fi
aws logs put-retention-policy --log-group-name "$group" --retention-in-days "$days"

# The bucket. One of this name in another account is not used: making it then fails, and so does the script.
if ! aws s3api head-bucket --bucket "$bucket" --expected-bucket-owner "$account" >/dev/null 2>&1; then
  if [ "$region" = us-east-1 ]; then
    aws s3api create-bucket --bucket "$bucket" --object-lock-enabled-for-bucket >/dev/null
  else
    aws s3api create-bucket --bucket "$bucket" --object-lock-enabled-for-bucket \
      --create-bucket-configuration "LocationConstraint=$region" >/dev/null
  fi
fi
aws s3api put-public-access-block --bucket "$bucket" --public-access-block-configuration \
  BlockPublicAcls=true,IgnorePublicAcls=true,BlockPublicPolicy=true,RestrictPublicBuckets=true
if [ "$(aws s3api get-bucket-versioning --bucket "$bucket" --query Status --output text)" != Enabled ]; then
  aws s3api put-bucket-versioning --bucket "$bucket" --versioning-configuration Status=Enabled
fi
aws s3api put-object-lock-configuration --bucket "$bucket" --object-lock-configuration \
  "{\"ObjectLockEnabled\":\"Enabled\",\"Rule\":{\"DefaultRetention\":{\"Mode\":\"$mode\",\"Days\":$days}}}"
cat >"$dir/lifecycle.json" <<EOF
{"Rules":[{"ID":"ExpireLogs","Status":"Enabled","Filter":{"Prefix":""},"Expiration":{"Days":$days},
"NoncurrentVersionExpiration":{"NoncurrentDays":1},"AbortIncompleteMultipartUpload":{"DaysAfterInitiation":1}},
{"ID":"DropMarkers","Status":"Enabled","Filter":{"Prefix":""},"Expiration":{"ExpiredObjectDeleteMarker":true}}]}
EOF
aws s3api put-bucket-lifecycle-configuration --bucket "$bucket" --lifecycle-configuration "file://$dir/lifecycle.json"

# Only this trail may write to it.
trail_arn="arn:aws:cloudtrail:$region:$account:trail/$trail"
cat >"$dir/bucket.json" <<EOF
{"Version":"2012-10-17","Statement":[
{"Sid":"TrailReadsAcl","Effect":"Allow","Principal":{"Service":"cloudtrail.amazonaws.com"},"Action":"s3:GetBucketAcl",
"Resource":"arn:aws:s3:::$bucket","Condition":{"StringEquals":{"aws:SourceArn":"$trail_arn"}}},
{"Sid":"TrailWrites","Effect":"Allow","Principal":{"Service":"cloudtrail.amazonaws.com"},"Action":"s3:PutObject",
"Resource":"arn:aws:s3:::$bucket/AWSLogs/$account/*",
"Condition":{"StringEquals":{"s3:x-amz-acl":"bucket-owner-full-control","aws:SourceArn":"$trail_arn"}}}]}
EOF
aws s3api put-bucket-policy --bucket "$bucket" --policy "file://$dir/bucket.json"

# The trail.
if aws cloudtrail get-trail --name "$trail" >/dev/null 2>&1; then
  verb=update-trail
else
  verb=create-trail
fi
aws cloudtrail "$verb" --name "$trail" --s3-bucket-name "$bucket" --is-multi-region-trail \
  --include-global-service-events --enable-log-file-validation --query TrailARN --output text
relay_arn="arn:aws:sts::$account:assumed-role/$role/"
cat >"$dir/events.json" <<EOF
[{"Name":"Changes to the account","FieldSelectors":[{"Field":"eventCategory","Equals":["Management"]},
{"Field":"readOnly","Equals":["false"]}]},
{"Name":"The relay's tables","FieldSelectors":[{"Field":"eventCategory","Equals":["Data"]},
{"Field":"resources.type","Equals":["AWS::DynamoDB::Table"]},
{"Field":"resources.ARN","StartsWith":["$tables/$subscribers","$tables/$limits"]},
{"Field":"userIdentity.arn","NotStartsWith":["$relay_arn"]}]},
{"Name":"Writes to report files","FieldSelectors":[{"Field":"eventCategory","Equals":["Data"]},
{"Field":"resources.type","Equals":["AWS::S3::Object"]},{"Field":"readOnly","Equals":["false"]},
{"Field":"resources.ARN","StartsWith":["arn:aws:s3:::$uploads/"]},
{"Field":"userIdentity.arn","NotStartsWith":["$relay_arn"]}]}]
EOF
aws cloudtrail put-event-selectors --trail-name "$trail" --advanced-event-selectors "file://$dir/events.json" >/dev/null
aws cloudtrail start-logging --name "$trail"

# The role. A Deny wins over every Allow, so this holds whatever else is put on it.
cat >"$dir/role.json" <<EOF
{"Version":"2012-10-17","Statement":[
{"Sid":"OnlyWhatTheRelayDoes","Effect":"Deny","NotAction":["dynamodb:UpdateItem","dynamodb:Scan","s3:PutObject",
"s3:GetObject","ses:SendEmail","logs:CreateLogGroup","logs:CreateLogStream","logs:PutLogEvents"],"Resource":"*"},
{"Sid":"OnlyItsTables","Effect":"Deny","Action":"dynamodb:*",
"NotResource":["$tables/$subscribers","$tables/$limits"]},
{"Sid":"OnlyItsFiles","Effect":"Deny","Action":"s3:*",
"NotResource":["arn:aws:s3:::$uploads/uploads/*","arn:aws:s3:::$uploads/reports/*"]}]}
EOF
aws iam put-role-policy --role-name "$role" --policy-name fm-lens-limits --policy-document "file://$dir/role.json"

# The tables.
for table in "$subscribers" "$limits"; do
  if [ "$(aws dynamodb describe-table --table-name "$table" \
    --query Table.DeletionProtectionEnabled --output text)" != True ]; then
    aws dynamodb update-table --table-name "$table" --deletion-protection-enabled \
      --query TableDescription.TableName --output text
  fi
done
echo "The audit trail goes to $bucket, kept for $days days ($mode)."
