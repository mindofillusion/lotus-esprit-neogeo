"""Contrôle des résultats de référence et, en option, du rendu local."""
from pathlib import Path
import argparse
import csv
import hashlib

ROOT = Path(__file__).resolve().parents[1]
MEASURES = ROOT / "mesures"
HASHES = {
    "native.rgb": "eb394cd8f2a7c53afb214163159869027ad1db91835af0c915aa4b770e98fc6f",
    "traffic.mask": "8a8e809f820754d28c724897abeafd7f6e45ce0512da04ba8e570472a7ec7af8",
}


def rows(name):
    with (MEASURES / name).open(encoding="utf-8", newline="") as stream:
        return [{k: int(v) for k, v in row.items()} for row in csv.DictReader(stream)]


def check(ok, message):
    if not ok:
        raise SystemExit(message)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--frames", type=Path, help="répertoire produit par same_passages")
    args = parser.parse_args()
    road = rows("projection.csv")
    check(len(road) == 6300 and sum(r["rows"] for r in road) == 377980, "Projection incomplète")
    for n, r in enumerate(road):
        check(r["frame"] == 14900 + n and all(v == 0 for k, v in r.items()
              if k.startswith("delta_")), f"Écart de projection à la trame {14900+n}")
    frames = rows("images.csv")
    check(len(frames) == 314, "Nombre de vues inattendu")
    for n, r in enumerate(frames, 1):
        check(r["trame"] == 14900 + n * 20 and r["pixels_total"] == 30720
              and 0 <= r["pixels_identiques"] <= 30720
              and 0 <= r["ecarts_trafic_px"] <= r["trafic_visible_px"] <= 30720,
              f"Vue {n} incohérente")
    equal = sum(r["pixels_identiques"] for r in frames)
    exact = sum(r["pixels_identiques"] == 30720 for r in frames)
    print(f"{equal}/{314*30720} pixels identiques, {exact} vues exactes sur 314")
    print("Écarts sur le trafic visible", sum(r["ecarts_trafic_px"] for r in frames))
    if args.frames:
        for name, digest in HASHES.items():
            check(hashlib.sha256((args.frames / name).read_bytes()).hexdigest() == digest,
                  f"Le rendu diffère de la version 0.6.1 pour {name}")
            print(name, "OK")


if __name__ == "__main__":
    main()
