#!/bin/bash
# Unisce una PR di pampa-stack/shiftanything con le prove.
# uso: tools/unisci_pr.sh PR SHA_COMPLETO_DELLA_TESTA FILE_PROVE.md
# 1) la testa deve essere ancora SHA; 2) si ferma se un commento o una revisione GitHub sulla testa ha gravi aperti
# (#717, #721); 3) tag di rollback sulla punta di main (GraphQL), riusabile se esiste già sullo stesso commit;
# 4) ricontrolla i gravi; 5) pubblica le prove; 6) ricontrolla i gravi una terza volta subito prima del merge;
# 7) unisce con --match-head-commit.
set -u
N=$1; SHA=$2; P=$3
R=pampa-stack/shiftanything
QUI=$(dirname "$0")
H=$(gh pr view "$N" --repo "$R" --json headRefOid --jq .headRefOid) || exit 1
[ "$H" = "$SHA" ] || { echo "testa cambiata: $H"; exit 1; }
D=$(gh api "repos/$R/commits/$SHA" --jq .commit.committer.date) || exit 1
gravi() {
  local pr esito
  pr=$(gh pr view "$N" --repo "$R" --json comments,reviews) || { echo "NON UNISCO: gh non ha letto commenti e revisioni"; return 1; }
  printf '%s' "$pr" | python3 "$QUI/controlla_gravi.py" "$SHA" "$D"; esito=$?
  [ "$esito" = 0 ] && return 0
  [ "$esito" = 1 ] && echo "NON UNISCO: gravi aperti sulla testa" || echo "NON UNISCO: il controllo dei gravi non ha potuto decidere"
  return 1
}
gravi || exit 1
Q='{repository(owner:"pampa-stack",name:"shiftanything"){id ref(qualifiedName:"refs/heads/main"){target{oid}}}}'
read -r ID M < <(gh api graphql -f query="$Q" --jq '.data.repository | "\(.id) \(.ref.target.oid)"') || exit 1
[ -n "${M:-}" ] || exit 1
TAG="rollback-pre-$N-$(date -u +%Y%m%d)-${M:0:7}"
ESISTE=$(gh api "repos/$R/git/ref/tags/$TAG" --jq .object.sha 2>/dev/null) || ESISTE=""
if [ "$ESISTE" = "$M" ]; then
  echo "$TAG c'è già sulla punta di main $M: lo riuso"
elif [ -n "$ESISTE" ]; then
  echo "NON UNISCO: $TAG esiste su un altro commit ($ESISTE)"; exit 1
else
  CREA="mutation(\$r:ID!,\$n:String!,\$o:GitObjectID!){createRef(input:{repositoryId:\$r,name:\$n,oid:\$o}){ref{name}}}"
  gh api graphql -f query="$CREA" -f r="$ID" -f n="refs/tags/$TAG" -f o="$M" --jq .data.createRef.ref.name || exit 1
fi
gravi || exit 1
gh pr comment "$N" --repo "$R" --body-file "$P" >/dev/null || exit 1
gravi || exit 1
gh pr merge "$N" --repo "$R" --merge --match-head-commit "$SHA" || exit 1
gh pr view "$N" --repo "$R" --json state,mergeCommit --jq "\"$N \"+.state+\" \"+(.mergeCommit.oid // \"(commit di unione non ancora disponibile)\")"
