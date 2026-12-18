# Orbulle

Bubble shooter en mode infini, en Rust, aux couleurs [Catppuccin Mocha](https://catppuccin.com).

Vise, tire, et éclate les groupes de trois bulles ou plus de la même couleur. Les bulles qui ne tiennent plus au plafond tombent et rapportent un bonus. Chaque tir raté rapproche le plafond : quand une bulle franchit la ligne rouge, la partie est finie.

## Fonctionnalités

- Mode infini : une nouvelle ligne arrive après plusieurs tirs ratés, et la difficulté monte avec les niveaux (de 4 à 6 couleurs).
- Combos : les tirs réussis à la suite multiplient les points.
- Tableau des 10 meilleurs scores, avec saisie du nom.
- Un smiley différent par couleur, pour jouer sans distinguer les teintes.
- Sons synthétisés à la volée, sans aucun fichier audio.
- Rendu net en HiDPI, Wayland natif (repli sur X11).

## Commandes

| Action | Touches |
|---|---|
| Viser | souris, ou ← → / Q D (Maj pour viser finement) |
| Tirer | clic gauche, Espace, ↑ ou Z |
| Échanger avec la bulle suivante | clic droit, Tab ou ↓ |
| Pause | P ou Échap |
| Son | M |
| Smileys | S |

## Compiler et lancer

Il faut [Rust](https://rustup.rs) et, sous Linux, les bibliothèques ALSA, X11/Wayland et OpenGL (déjà présentes sur la plupart des bureaux).

```sh
cargo run --release
```

Les records sont enregistrés dans `~/.local/share/orbulle/records.tsv`.

## Crédits

- Moteur : [macroquad](https://github.com/not-fl3/macroquad).
- Police : DejaVu Sans Bold, voir `assets/DejaVu-LICENSE.txt`.
- Palette : [Catppuccin](https://github.com/catppuccin/catppuccin).
