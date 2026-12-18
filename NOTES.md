# ScreenExpansionKit — notes de mise en service (2026-12-18)

Écran externe SPI du kit « flip » AliExpress (conçu pour le Cardputer ADV) branché sur le
connecteur **EXT 2.54-14P** d'un **Cardputer Zero** (Gh0st OS, Debian 13 trixie, noyau 6.18,
(adresse SSH non consignée ici)). Statut : **fonctionne**, miroir de l'écran interne validé (« carrément
mieux » en 16 bits / 40 MHz, fluidité pas parfaite).

## Matériel — ce qui est établi

| Élément | Valeur | Source |
|---|---|---|
| Écran | **320×240** paysage, contrôleur ILI9488-compatible, SPI 4 fils sans MISO | mesuré (webcam) |
| Annonce / discussion GitHub | disent « ILI9488 480×320 » — **faux pour ce module** | AndyAiCardputer/zx-spectrum-cardputer-external#1 |
| Alimentation | 5 V du connecteur EXT, **coupée par défaut** | sysfs |
| Tension logique | non vérifiée (VCC du module sur broche 5 V, aucun dégât constaté) | — |

### Câblage (EXT du Zero, brochage d'après docs.m5stack.com/en/CardputerZero)

| Fil | Broche EXT | GPIO CM0 | Rôle Linux |
|---|---|---|---|
| SCK | 7 | G11 | SPI0_CLK (partagé avec l'écran interne) |
| MOSI | 9 | G10 | SPI0_MOSI (partagé) |
| CS | 13 | G7 | SPI0_CS1 → `/dev/spidev0.1` |
| DC | 5 | G22 | GPIO libre (libgpiod) |
| RST | 1 | G26 | GPIO libre (libgpiod) |
| GND / VCC | 4 / 6 (ou 2) | — | 5VOUT = broche 6 |

Broches 1 et 3 (HAT_P0/P1) sont G26/G23 par défaut (M5IOE1 `PYG1_HAT_SW` bas).

## Réglages qui marchent

- **Alimentation** : `echo 1 > /sys/class/leds/ext_5v_out/brightness` (groupe `gpio`, sans root).
  Non persistant : retombe à 0 au reboot. Sans ça, écran totalement éteint.
- **Init** (séquence de la discussion GitHub) : reset matériel, `SWRESET`, `C0 17 15`, `C1 41`,
  `C5 00 12 80`, `B1 A0`, `B4 02`, `B6 02 22 3B`, `B7 C6`, `F7 A9 51 2C 82`,
  `COLMOD` , `MADCTL 0x88`, **`INVON 0x21`**, `SLPOUT` (+120 ms), `DISPON`, +300 ms.
- **`INVON` obligatoire** : sans lui les couleurs sont inversées (blanc↔noir).
- **`MADCTL 0x88`** = paysage à l'endroit (`0x48` = tourné de 180°, `0x08`/`0xC8` = miroirs).
  Ne pas utiliser le bit `MV` (0x20) : la fenêtre ne tombe pas où l'on croit.
- **Fenêtre** : `CASET 0..319`, `PASET 0..239`, `RAMWR`.
- **COLMOD** : `0x66` (18 bits, 3 octets/pixel, 6 bits de poids fort utilisés) ou
  **`0x55` (16 bits, RGB565)** — accepté par ce module, couleurs correctes, ~⅓ de données en moins.
- **SPI** : mode 0, **40 MHz** sans bruit (20 MHz = prudent, 50 MHz non testé).
  Blocs de 4095 octets (multiple de 3) en 18 bits, 4096 en 16 bits (`spidev` bufsiz = 4096).
- **Débit mesuré** (une image 320×170) : 18 bits 20 MHz = 69 ms ; 40 MHz = 36 ms ;
  16 bits 40 MHz = 24 ms ; 16 bits 50 MHz = 19 ms.

## Pièges rencontrés (à ne pas refaire)

1. **Résolution annoncée fausse** : écrire 480 lignes dans une mémoire de 240 les fait
   « reboucler » sur le haut. Symptômes : seuls les coins du bas restent, bandes coupées,
   image « qui se dégrade ». J'ai accusé à tort vitesse SPI, CS, bruit du bus partagé, mauvaise
   gestion du `RAMWR` — tout ça était faux. **Test décisif** : bandes horizontales de 6 couleurs.
2. **5 V coupé** : « rien ne se passe » = rail éteint, pas un problème de pilote.
3. `pkill -f <nom du script>` via `ssh` **tue sa propre session** (la ligne de commande contient
   le motif).
4. Webcam : l'exposition auto sature (écran « tout blanc »). Verrouiller :
   `v4l2-ctl -d /dev/video0 -c auto_exposure=1 -c exposure_time_absolute=25 -c backlight_compensation=0`,
   puis **restaurer** `auto_exposure=3 backlight_compensation=3`.
5. Petite encoche sur un coin du motif = **film de protection** de l'écran, pas un défaut.
6. Pas de `sudo` sans mot de passe sur le Zero ; ne pas arrêter `teevee` (appli de l'utilisateur).

## Mode miroir (livré)

- Code : `tools/ili9488_mirror.py` (Python 3 + numpy + spidev + libgpiod v2), unité systemd
  *utilisateur* `tools/ili9488-mirror.service`.
- Déployé sur le Zero : `~/.local/bin/ili9488-mirror`, `~/.config/systemd/user/ili9488-mirror.service`.
  Commandes : `systemctl --user start|stop|status ili9488-mirror`. **Pas activé au boot** (en attente).
- Principe : lit `/dev/fb0` (écran interne, 320×170 RGB565, stride 640), le centre dans le
  320×240 (35 lignes noires haut/bas, pas de mise à l'échelle), ne renvoie que la bande de lignes
  qui a changé, polling ≤ 30 Hz. L'unité allume le 5 V au démarrage et le coupe à l'arrêt.
- Options : `--speed` (défaut 40 000 000), `--depth 16|18` (défaut 16), `--fps`, `--no-power`, `--fb`.
- Mesures en lecture de vidéo : fb0 change ~48 fois/s (par morceaux), lecture 0,1 ms,
  conversion 18 bits 3,9 ms/image ; `teevee` ≈ 77 % CPU.

## Limites connues / pistes

- **`spi0` est partagé** entre écran interne (CS0) et externe (CS1) : les transferts sont
  sérialisés, donc le débit utile est amputé de celui de l'écran interne.
- Pas de synchro TE (tearing possible), pas de mise à l'échelle, pas de rotation configurable.
- Pas de gestion de la veille / de l'extinction de l'écran interne, ni de la luminosité du module.
- Plus de fluidité : 50 MHz (à valider), réduire la zone envoyée, `spidev` bufsiz plus grand
  (root), DMA/ioctl groupé plutôt que de nombreux `write`, source plus légère.
- Écran interne : ST7789 320×170 (`panel-mipi-dbi-spi`), pour mémoire.

## Prochaine étape

Application/service **Rust** dans la zerostack (voir dossiers voisins : `ZeroClaude`,
`zeromount`, `zeronetcdp`, `zerostack-*` …) pour gérer l'écran externe, éventuellement
remplaçant le service Python.
