# ABOUTME: Test driver: starts an interactive zsh in a pty, types one line and presses Tab once.
# ABOUTME: Usage: zsh -f first_tab.zsh <zdotdir> <line>. The zdotdir's .zshrc logs the match count.
zmodload zsh/zpty || exit 2
zd=$1 line=$2
out=

drain() {
  local chunk
  while zpty -r -t z chunk; do out+=$chunk; done
}

zpty z "ZDOTDIR=${(q)zd} zsh -d -i"
for i in {1..200}; do
  drain
  [[ $out == *READY* ]] && break
  sleep 0.05
done
zpty -w -n z "$line"$'\t'
for i in {1..200}; do
  drain
  [[ -s $zd/log ]] && break
  sleep 0.05
done
zpty -w z exit
sleep 0.1
drain
zpty -d z
print -r -- "$out" > $zd/pty
