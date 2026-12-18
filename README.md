# ToiletDestructor

## Contexte

Le jeu se déroule à l'ESEO, dans le hall d'accueil du site. Il repose sur le principe du chasseur et du chassé : le joueur incarne le chassé. En atteignant les toilettes, il déclenche la poursuite du chasseur (`Cleaner` dans le code), puis doit lui échapper le plus longtemps possible. La partie se termine quand le chasseur le touche. Le temps de survie est comparé au meilleur temps, sauvegardé dans le fichier `record.txt`.

Le jeu est jouable en clonant le dépot puis en lançant l'exécution:

```bash
git clone https://github.com/f-lorent/ToiletDestructor.git
cd ToiletDestructor
cargo run
```

## Contrôles

Le personnage se déplace avec les flèches directionnelles.

## Explication des modules

| Module | Explication |
|-|-|
| `main.rs` | Point d'entrée. Initialise les personnages et la carte, contient la boucle principale, démarre le timer, détecte la fin de partie (capture ou fin du délai) et gère la sauvegarde du meilleur score dans un fichier texte `record.txt`. |
| `game.rs` | Structure `Game` : dessin de la scène (carte puis personnages), lecture des flèches directionnelles (`Movement`) et écran de fin de partie. |
| `player.rs` | Type `Caracter` et enum `Class` (joueur ou chasseur). Gère le chargement des sprites, le déplacement du joueur au clavier, la poursuite automatique du chasseur, la détection de capture (distance), la proximité des toilettes et les hitbox. Les collisions avec les murs passent par `GameMap::is_blocked`. |
| `map.rs` | Chargement de la carte Tiled (`.tmj`), mise à l'échelle, dessin des calques, rectangles de collision, et bandeau d'information (`print_information`). |
| `stopwatch.rs` | Timer inspiré du watchdog en C développé en E4 pour le projet Prose. Un thread dort pendant le délai demandé puis appelle un callback, sauf si le watchdog a été annulé. Le callback ne dessine rien : il lève un `AtomicBool` lu par la boucle principale. Contrairement au code C, les timers POSIX ne sont pas utilisés : la bibliothèque standard de Rust ne les expose pas, il faudrait du code `unsafe` via `libc`. `thread::sleep` s'appuie lui aussi sur l'horloge du noyau, via la bibliothèque standard. |

## Répartition du travail

Projet réalisé individuellement.

## Sources et crédits

- Bibliothèques : `macroquad`, `macroquad-tiled`, `rand`.
- Carte : réalisée avec Tiled avec des imports depuis itch.io.
- Sprites (`bob.png`, `adam.png`) et tilesets : itch.io.
- Timer : adapté de mon code C du projet Prose (E4).

## Bibliothèques externes et fonctionnalités Rust

- `macroquad` : fenêtre, dessin, lecture clavier, `async fn main` avec `next_frame().await`.
- `macroquad-tiled` : lecture des cartes Tiled et dessin des tuiles.
- `std::thread`, `Arc` et `AtomicBool` : Timer dans un thread séparé, avec un état partagé sans mutex.
- Pointeur de fonction `fn()` : callback du Timer, comme en C.
- `include_bytes!` : sprites intégrés à l'exécutable.

### Trait `Drawable`

**Problème.** À l'origine, `Game::draw` prenait en paramètre deux `Caracter` précis. Pour dessiner un nouvel élément (une porte, un objet), il fallait modifier la signature de la fonction.

**Solution.** Le trait `Drawable` décrit un comportement : « savoir se dessiner ». `Game` n'a plus besoin de connaître le type exact des entités, seulement de savoir qu'elles respectent ce contrat.

    pub trait Drawable {
        fn draw(&self, view: &View);
    }

    impl Drawable for Caracter {
        fn draw(&self, view: &View) {
            self.caracter_draw(view);
        }
    }

`Game::draw` reçoit une liste de `&dyn Drawable` :

    pub fn draw(&self, entities: &[&dyn Drawable]) { ... }

L'appel devient `game.draw(&[&caracters.main_c, &caracters.cleaners])`.

**Intérêt et limites.** Ajouter un nouvel élément dessinable ne demande qu'un `impl Drawable` et son ajout à la liste, sans modifier `Game` (principe ouvert/fermé). Aujourd'hui, seul `Caracter` implémente le trait, donc le gain est surtout préparatoire. Il deviendrait réellement utile en séparant `Caracter` en deux types (`Player` et `Cleaner`), piste d'amélioration évoquée plus tard.

## Warnings

Aucun warning n'est présent

## Limites du jeu

Le chasseur utilise un algorithme de poursuite très sommaire. Il compare les différences de position en x et en y avec celles du joueur, puis se déplace sur l'axe où l'écart est le plus grand. Quand il détecte qu'il ne bouge plus, il change d'axe. Dans une carte ouverte, cela suffit. Avec des obstacles, il peut rester bloqué, car il ne planifie aucun chemin.

## Limites du code

Le code est fonctionnel et ne contient aucun bloc `unsafe`. Plusieurs améliorations restent possibles :

- Séparer `Caracter` en deux types, `Player` et `Cleaner` : le joueur embarque aujourd'hui le code de déplacement automatique du chasseur. Rust n'ayant pas d'héritage, on passerait par un trait ou de la composition.
- Remplacer l'algorithme de poursuite par un A* pour éviter les blocages.
- Supprimer la table `COLLISION` codée en dur dans `player.rs`, qui duplique le calque de collision de la carte Tiled.
- Enfin, l'organisation générale mériterait d'être revue pour obtenir une architecture plus cohérente et mieux séparer les fonctions des modules : la conception logicielle de tête montre clairement ses limites ^^

## Utilisation de l'IA

Le fichier `map.rs` a été entièrement développé par une IA agentique (Mistral Vibe + GLM). Une IA générative en version web a servi pour de l'aide, du debug et des refactorisations ponctuelles.
