#!/bin/bash
# Unisce una PR di pampa-stack/shiftanything con le prove.
# uso: tools/unisci_pr.sh PR SHA_COMPLETO_DELLA_TESTA FILE_PROVE.md
# 1) la testa deve essere ancora SHA; 2) si ferma se un commento di revisione sulla testa ha gravi aperti;
# 3) pubblica le prove; 4) tag di rollback sulla punta di main (GraphQL); 5) unione con --match-head-commit.
set -u
N=$1; SHA=$2; P=$3
R=pampa-stack/shiftanything
H=$(gh pr view "$N" --repo "$R" --json headRefOid --jq .headRefOid) || exit 1
[ "$H" = "$SHA" ] || { echo "testa cambiata: $H"; exit 1; }
D=$(gh api "repos/$R/commits/$SHA" --jq .commit.committer.date) || exit 1
gh pr view "$N" --repo "$R" --json comments | python3 "$(dirname "$0")/controlla_gravi.py" "$SHA" "$D" || { echo "NON UNISCO: gravi aperti sulla testa"; exit 1; }
gh pr comment "$N" --repo "$R" --body-file "$P" >/dev/null || exit 1
Q='{repository(owner:"pampa-stack",name:"shiftanything"){id ref(qualifiedName:"refs/heads/main"){target{oid}}}}'
read -r ID M < <(gh api graphql -f query="$Q" --jq '.data.repository | "\(.id) \(.ref.target.oid)"') || exit 1
[ -n "${M:-}" ] || exit 1
CREA="mutation(\$r:ID!,\$n:String!,\$o:GitObjectID!){createRef(input:{repositoryId:\$r,name:\$n,oid:\$o}){ref{name}}}"
gh api graphql -f query="$CREA" -f r="$ID" -f n="refs/tags/rollback-pre-$N-$(date -u +%Y%m%d)" -f o="$M" --jq .data.createRef.ref.name || exit 1
gh pr merge "$N" --repo "$R" --merge --match-head-commit "$SHA" || exit 1
gh pr view "$N" --repo "$R" --json state,mergeCommit --jq "\"$N \"+.state+\" \"+.mergeCommit.oid"
