# Paints everything a scene needs: bash bake/all.sh pillars redstar ...   Slow: up to half an hour each without a graphics card.
cd "$(dirname "$0")/.."; b() { python3 bake/bake.py "$@" || echo "FAILED $*"; }
for n in "$@"; do
  G=1; case $n in quasar|galaxy) G=8;; redstar) G=6;; esac
  [ $n = ringed ] || b $n gas 0 $G; b $n sky
  case $n in pillars|starbirth|quasar) SAMPLES=16 b $n flow;; esac
  case $n in pulsar|starbirth) b $n 4;; quasar) SIZE=2048x384 b $n 4;; ringed) SIZE=${GLOBE:-3072x1536} b $n 4;; esac
  export LEFT=1; [ $n = galaxy ] || b $n sky
  case $n in pillars) b $n gas; SAMPLES=16 b $n flow;; redstar) b $n gas 0 6;; remnant) b $n gas;; pulsar) b $n gas; b $n 4;; quasar) b $n 5;; esac
  unset LEFT
  case $n in galaxy|quasar|redstar) ;; esac; python3 bake/pack.py $n
done
