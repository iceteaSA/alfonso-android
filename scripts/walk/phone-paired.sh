# Runs on the computer with Connected Devices, and only reads. Exit 0: a phone is paired with it; 1: none is; 3: it can't tell.
# `devices list` is no proof: it has the phone from the sign-in on, and still has it after `unpair`.
ck() { if [ -n "${CK:-}" ]; then "$CK" "$@"; else /bin/bash "$HOME/Alfonso-CortexKit/alfonso.sh" ck "$@"; fi; }
listed=$(ck callosum expose show 2>/dev/null) || exit 3
for key in $(printf '%s\n' "$listed" | sed -nE 's/^[^ ].* ([0-9a-f]{64})$/\1/p'); do
  said=$(ck callosum peer access "$key" 2>/dev/null) || exit 3
  # The first line ends with "class phone", "class app", "class computer" or "class unknown".
  printf '%s\n' "$said" | head -1 | grep -q 'access: .*class phone$' && { echo "a phone is paired"; exit 0; }
done
echo "no phone is paired"; exit 1
