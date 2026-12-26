<div align="center">
  <h1><font color="#2ECC71">Mon serveur MCP</font></h1>
  <p><strong>Donnez vos propres outils à une IA, en partant de zéro, avec <a href="https://github.com/DeamonDev888/litemcp">LiteMCP</a>.</strong></p>
  <p>Vous n'avez besoin de connaître ni MCP, ni Rust. Il suffit de savoir copier, coller et taper une commande.</p>
  <p>
    <img src="https://img.shields.io/badge/niveau-d%C3%A9butant-F9D34C?style=for-the-badge" alt="Niveau débutant">
    <img src="https://img.shields.io/badge/Rust-1.85%2B-DEA584?style=for-the-badge&logo=rust" alt="Rust 1.85+">
    <a href="https://crates.io/crates/litemcp"><img src="https://img.shields.io/crates/v/litemcp?style=for-the-badge&label=LiteMCP&color=2ECC71" alt="Dernière version litemcp sur crates.io"></a>
  </p>
  <p>📖 <a href="https://deamondev888.github.io/litemcp-tuto/">Lire ce tuto sur le web</a> · 🤖 <a href="https://deamondev888.github.io/litemcp-tuto/agent.html">Le mode d'emploi à donner à votre IA</a> · ⭐ <a href="https://github.com/DeamonDev888/litemcp">Mettre une étoile à LiteMCP</a></p>
</div>

---

## Table des matières

**Comprendre**

- [C'est quoi, un serveur MCP ?](#cest-quoi-un-serveur-mcp-)
- [Les mots à connaître](#les-mots-à-connaître)

**Partie 1 : un serveur qui marche**

- [Étape 1 : installer Rust](#étape-1--installer-rust)
- [Étape 2 : créer le projet](#étape-2--créer-le-projet)
- [Étape 3 : écrire votre premier outil](#étape-3--écrire-votre-premier-outil)
- [Étape 4 : lancer le serveur](#étape-4--lancer-le-serveur)
- [Étape 5 : essayer l'outil avec MCP Control](#étape-5--essayer-loutil-avec-mcp-control)
- [Étape 6 : brancher votre IA](#étape-6--brancher-votre-ia)

**Partie 2 : d'autres outils**

- [Étape 7 : un outil qui analyse un texte](#étape-7--un-outil-qui-analyse-un-texte)
- [Étape 8 : un outil qui peut échouer](#étape-8--un-outil-qui-peut-échouer)
- [Étape 9 : un outil qui a de la mémoire](#étape-9--un-outil-qui-a-de-la-mémoire)
- [Étape 10 : en faire une vraie application](#étape-10--en-faire-une-vraie-application)

**En cas de besoin**

- [Ça ne marche pas ?](#ça-ne-marche-pas-)
- [Pour aller plus loin](#pour-aller-plus-loin)

---

## C'est quoi, un serveur MCP ?

Une IA comme Claude sait réfléchir et écrire, mais elle ne peut pas deviner,
toute seule, **quels outils existent** chez vous, ni **comment s'en servir
correctement**.

Un **serveur MCP** est un petit programme qui le lui explique. Pour chaque
**outil**, il annonce :

- **son nom**, par exemple `analyze` ;
- **à quoi il sert**, pour que l'IA sache quand le choisir ;
- **ce qu'il faut lui donner**, pour que l'IA l'appelle de la bonne façon.

L'IA lit cette liste, choisit l'outil adapté, et le serveur l'exécute pour elle :

```text
Vous   : « Combien de mots dans ce texte ? »
IA     : je vois un outil « analyze » qui compte les mots, je l'appelle
Serveur: { "words": 5 }
IA     : « Ce texte contient 5 mots. »
```

C'est tout. **Un outil est une fonction que vous écrivez, et que l'IA peut
appeler.** Dans ce tuto, vous allez écrire ce programme, l'essayer, puis le
brancher à votre IA.

## Les mots à connaître

Pas besoin de les apprendre par cœur : revenez ici si un mot vous bloque.

| Mot | Ce que ça veut dire |
|---|---|
| **MCP** | la « langue » commune entre les IA et les outils (*Model Context Protocol*) |
| **Serveur** | votre programme : il attend qu'on l'appelle, puis répond |
| **Client** | celui qui appelle : Claude Code, Cursor, MCP Control… |
| **Outil** (*tool*) | une fonction de votre programme que l'IA peut utiliser |
| **Terminal** | la fenêtre où l'on tape des commandes (PowerShell sous Windows) |
| **Rust** | le langage dans lequel on écrit le serveur |
| **Cargo** | l'assistant de Rust : il crée, télécharge, compile et lance |
| **LiteMCP** | la bibliothèque qui s'occupe de tout le côté MCP à votre place |
| **MCP Control** | une application avec des boutons, pour voir et essayer vos serveurs |
| `127.0.0.1` | « cet ordinateur-ci » : personne d'autre ne peut se connecter |
| **Port** (`23080`) | le numéro de la porte où votre serveur attend les appels |
| **JSON** | une façon d'écrire des données : `{ "name": "Alex" }` |

---

# Partie 1 : un serveur qui marche

## Étape 1 : installer Rust

**🪟 Windows**

1. Allez sur [rustup.rs](https://rustup.rs), téléchargez `rustup-init.exe` et lancez-le.
2. Il peut signaler qu'il manque les outils C++ de Visual Studio et proposer de
   les installer. **Acceptez** : sans eux, Rust ne peut pas fabriquer de programme.
   C'est un gros téléchargement, c'est normal.
3. Pour le reste, gardez les choix proposés (touche `Entrée`).

**🍎 macOS et 🐧 Linux**

Collez la commande affichée sur [rustup.rs](https://rustup.rs) dans un terminal.
Il faut aussi un compilateur C : `xcode-select --install` sous macOS,
`sudo apt install build-essential` sous Ubuntu ou Debian.

**Vérifiez**

**Fermez puis rouvrez votre terminal**, et tapez :

```bash
cargo --version
```

✅ **Vous devez voir** un numéro de version : `cargo 1.85.0 (ou plus récent)`.

---

## Étape 2 : créer le projet

Dans le terminal, tapez ces commandes **une par une** :

```bash
cargo new mon-premier-mcp
```

```bash
cd mon-premier-mcp
```

```bash
cargo add litemcp serde_json
```

La première crée un dossier, la deuxième entre dedans, la troisième ajoute les
deux bibliothèques nécessaires.

> 💡 **Restez dans ce dossier.** Toutes les commandes `cargo` du tuto se tapent
> depuis `mon-premier-mcp`. Si vous rouvrez un terminal, refaites d'abord le `cd`.

Voici ce que contient le dossier :

```text
mon-premier-mcp/
├── Cargo.toml      la fiche du projet (nom, bibliothèques)
└── src/
    └── main.rs     votre code : c'est le seul fichier que vous allez modifier
```

✅ **Vous devez voir**, à la fin de `Cargo.toml`, des lignes de ce genre (les
numéros peuvent être plus précis, comme `0.12.7`) :

```toml
[dependencies]
litemcp = "0.12"
serde_json = "1"
```

---

## Étape 3 : écrire votre premier outil

Ouvrez `src/main.rs` avec un éditeur de texte ([VS Code](https://code.visualstudio.com)
convient très bien). **Effacez tout**, collez ceci, et enregistrez :

```rust
use litemcp::prelude::*;
use serde_json::json;

const ADRESSE: &str = "127.0.0.1:23080";

/// Dit bonjour à quelqu'un
#[tool]
fn hello(name: String) -> ToolResult {
    Ok(json!({ "message": format!("Bonjour, {name} !") }))
}

fn main() -> std::io::Result<()> {
    println!("Mon serveur MCP démarre sur http://{ADRESSE}/mcp");

    ServerBuilder::new("mon-premier-mcp", "0.1.0")
        .legacy(true)
        .register(register_hello)
        .bind(ADRESSE)?
        .serve()
}
```

Il y a deux morceaux à repérer.

**1. L'outil**

| Dans le code | Ce que ça veut dire |
|---|---|
| `/// Dit bonjour à quelqu'un` | la **description** : l'IA la lit pour savoir quand utiliser l'outil |
| `#[tool]` | « cette fonction est un outil MCP » |
| `fn hello(name: String)` | l'outil s'appelle `hello` et demande un texte, `name` |
| `Ok(json!({ … }))` | « tout va bien, voici la réponse » |

**2. Le serveur** (dans `main`, la fonction exécutée au démarrage)

| Dans le code | Ce que ça veut dire |
|---|---|
| `ServerBuilder::new(…)` | crée le serveur, avec son nom et sa version |
| `.legacy(true)` | accepte aussi les clients MCP plus anciens : gardez cette ligne |
| `.register(register_hello)` | ajoute l'outil `hello` au serveur |
| `.bind(ADRESSE)?` | réserve l'adresse et le port |
| `.serve()` | attend les appels, jusqu'à ce que vous arrêtiez le programme |

> 💡 **D'où sort `register_hello` ?** `#[tool]` le fabrique tout seul : c'est
> toujours `register_` suivi du nom de votre fonction.

---

## Étape 4 : lancer le serveur

```bash
cargo run
```

La première fois, Cargo télécharge et compile les bibliothèques : c'est plus
long que les fois suivantes.

✅ **Vous devez voir** :

```text
Mon serveur MCP démarre sur http://127.0.0.1:23080/mcp
```

Et ensuite… **plus rien ne se passe, c'est normal**. Le serveur tourne et attend
qu'on l'appelle. **Laissez cette fenêtre ouverte.**

Vérifiez qu'il est vivant en ouvrant cette adresse dans votre navigateur :
[http://127.0.0.1:23080/health](http://127.0.0.1:23080/health). La page affiche
juste `ok`.

> ⚠️ N'ouvrez pas l'adresse en `/mcp` dans le navigateur : elle est réservée aux
> clients MCP, et vous verriez une erreur `POST only` alors que tout va bien.

| Pour… | Faites… |
|---|---|
| arrêter le serveur | `Ctrl+C` dans sa fenêtre |
| le relancer | `cargo run` |
| prendre en compte une modification du code | `Ctrl+C`, puis `cargo run` |

---

## Étape 5 : essayer l'outil avec MCP Control

[**MCP Control**](https://github.com/DeamonDev888/mcp-control) est une
application gratuite qui affiche vos serveurs MCP et permet d'essayer leurs
outils en cliquant.

### L'installer

| Votre système | À télécharger |
|---|---|
| 🪟 **Windows** | [mcp-control-desktop-windows-x86_64-setup.exe](https://github.com/DeamonDev888/mcp-control/releases/latest/download/mcp-control-desktop-windows-x86_64-setup.exe) |
| 🍎 **macOS** | [mcp-control-desktop-macos-universal](https://github.com/DeamonDev888/mcp-control/releases/latest/download/mcp-control-desktop-macos-universal) |
| 🐧 **Linux** | [mcp-control-desktop-linux-x86_64](https://github.com/DeamonDev888/mcp-control/releases/latest/download/mcp-control-desktop-linux-x86_64) |

- **Windows** affiche « application non reconnue », parce que l'application n'est
  pas signée : **Informations complémentaires**, puis **Exécuter quand même**.
- **macOS** et **Linux** : rendez le fichier exécutable avec `chmod +x`, puis
  lancez-le. Sous macOS, la première fois : clic droit, puis **Ouvrir**.

### Trouver votre serveur

Votre serveur doit tourner (étape 4). Ouvrez MCP Control et cliquez sur **⟳**, en
haut à droite. `mon-premier-mcp` apparaît dans la liste de gauche, ou bien dans
**Détectés, non suivis** : cliquez alors sur **Suivre**.

✅ **Vous devez voir** un point vert et l'état **UP** à côté de son nom.

<p align="center">
  <img src="assets/mcp-control-detail.png" alt="MCP Control : la liste des serveurs à gauche, le serveur sélectionné et ses outils à droite" width="820">
</p>
<p align="center"><i>À gauche, les serveurs. À droite, le serveur choisi et ses outils.
(Image d'exemple : votre liste sera différente.)</i></p>

### Essayer `hello`

1. Cliquez sur `mon-premier-mcp`, puis sur l'outil `hello`.
2. Sous **Tester l'outil en direct**, écrivez :

   ```json
   { "name": "Alex" }
   ```

3. Cliquez sur **Exécuter**.

✅ **Vous devez voir**, dans la réponse, `"message": "Bonjour, Alex !"`.

🎉 Votre premier outil fonctionne.

**Essayez aussi avec `{}`**, donc sans le nom. Le serveur répond :

```text
Invalid arguments: `arguments.name` is required
```

Vous n'avez pourtant écrit aucune vérification. LiteMCP sait que `name` est un
texte obligatoire parce que vous avez écrit `name: String`. L'IA reçoit ce même
message, ce qui lui permet de se corriger toute seule.

---

## Étape 6 : brancher votre IA

Choisissez **une seule** des sections ci-dessous. Dans tous les cas, **votre
serveur doit tourner** pour que l'IA puisse s'en servir.

### Claude Code

Dans un **deuxième** terminal (le premier est occupé par le serveur) :

```bash
claude mcp add --scope user --transport http mon-premier-mcp http://127.0.0.1:23080/mcp
```

`--scope user` rend l'outil disponible dans tous vos projets. Relancez Claude
Code, puis tapez `/mcp` : `mon-premier-mcp` doit être dans la liste.

### Cursor

Dans le fichier `.cursor/mcp.json` de votre dossier personnel :

```json
{
  "mcpServers": {
    "mon-premier-mcp": {
      "type": "http",
      "url": "http://127.0.0.1:23080/mcp"
    }
  }
}
```

### Hermes Agent

Dans `config.yaml` :

```yaml
mcp_servers:
  mon-premier-mcp:
    url: "http://127.0.0.1:23080/mcp"
```

### Claude Desktop

Son fichier de configuration lance des programmes, il n'est pas prévu pour une
adresse comme la nôtre. On passe donc par MCP Control, qui fait le relais :

1. Dans MCP Control : **Accès**, puis **Appairage**.
2. Cochez `lecture` et `execution`, puis cliquez sur **Appairer ce poste maintenant**.
3. Copiez le bloc **Claude Desktop / Cursor / VS Code**, affiché juste en dessous.
4. Dans Claude Desktop : **Paramètres**, **Développeur**, **Modifier la config**.
   Collez le bloc, enregistrez, et relancez Claude Desktop.

> 💡 Si le fichier contient déjà quelque chose, n'écrasez rien : ajoutez
> seulement la partie `"mcp-control": { … }` dans `mcpServers`.

Par ce chemin, l'IA voit **tous** les serveurs de MCP Control. Quand elle veut
utiliser un outil, MCP Control vous demande d'abord votre accord, dans
**Accès**, puis **Confirmations**.

### Le moment de vérité

Demandez à votre IA :

> Utilise l'outil hello de mon-premier-mcp pour saluer Alex.

✅ **Vous devez voir** l'IA appeler `hello` et répondre « Bonjour, Alex ! ».

**La partie 1 est terminée : vous avez un vrai serveur MCP, branché à une vraie IA.**

---

# Partie 2 : d'autres outils

Pour ajouter un outil, il y a toujours **trois gestes** :

1. **Coller la fonction** juste au-dessus de `fn main()`.
2. **Ajouter sa ligne `.register(…)`** sous celle de `hello`.
3. **Relancer** le serveur : `Ctrl+C`, puis `cargo run`.

Dans MCP Control, cliquez ensuite sur **Sonder** pour voir apparaître le nouvel outil.

## Étape 7 : un outil qui analyse un texte

**Geste 1**, au-dessus de `fn main()` :

```rust
/// Statistiques d'un texte (mots, caractères, mot le plus long)
#[tool]
fn analyze(text: String, uppercase: Option<bool>) -> ToolResult {
    let longest = text
        .split_whitespace()
        .max_by_key(|mot| mot.chars().count())
        .unwrap_or("");

    let mut resultat = json!({
        "words": text.split_whitespace().count(),
        "chars": text.chars().count(),
        "longest": longest,
    });

    if uppercase == Some(true) {
        resultat["shout"] = json!(text.to_uppercase());
    }

    Ok(resultat)
}
```

**Geste 2**, sous `.register(register_hello)` :

```rust
        .register(register_analyze)
```

**Geste 3** : relancez, puis essayez avec :

```json
{ "text": "le rust c est fort" }
```

✅ **Vous devez voir** `"words": 5`, `"chars": 18` et `"longest": "fort"`.

**La nouveauté : `Option<…>`.** Un paramètre `Option<bool>` est **facultatif**.
Ici, `text` est obligatoire et `uppercase` ne l'est pas. Si vous ajoutez
`"uppercase": true`, la réponse contient en plus le texte en majuscules.

Les types que vous pouvez utiliser :

| Vous écrivez | L'IA doit envoyer |
|---|---|
| `String` | un texte |
| `i64` | un nombre entier |
| `f64` | un nombre, à virgule ou non |
| `bool` | `true` ou `false` |
| `Vec<String>` | une liste de textes |
| `Option<String>` | un texte, ou rien |

---

## Étape 8 : un outil qui peut échouer

Que faire si l'IA demande de diviser par zéro ? On renvoie `Err` au lieu de `Ok`,
avec une explication.

**Geste 1**, au-dessus de `fn main()` :

```rust
/// Divise a par b (erreur si b vaut 0)
#[tool]
fn divide(a: f64, b: f64) -> ToolResult {
    if b == 0.0 {
        return Err("division par zéro".into());
    }
    Ok(json!({ "quotient": a / b }))
}
```

**Geste 2**, sous les autres `.register(…)` :

```rust
        .register(register_divide)
```

**Geste 3** : relancez, et essayez ces trois appels :

| Vous envoyez | Vous obtenez | Pourquoi |
|---|---|---|
| `{ "a": 10, "b": 4 }` | `"quotient": 2.5` | tout va bien |
| `{ "a": 10, "b": 0 }` | `isError: true` et « division par zéro » | **votre** code a refusé |
| `{ "a": "dix", "b": 4 }` | `expected a number` | **LiteMCP** a refusé, votre fonction n'a pas été appelée |

Dans les trois cas, le serveur continue de tourner. Écrivez des messages d'erreur
clairs : c'est l'IA qui les lit, et elle s'en sert pour vous expliquer le problème.

---

## Étape 9 : un outil qui a de la mémoire

Jusqu'ici, chaque appel oubliait le précédent. Voici un compteur, qui se
souvient tant que le serveur tourne.

**Avant tout**, ajoutez cette ligne en haut du fichier, sous les autres `use` :

```rust
use std::sync::atomic::{AtomicU64, Ordering};
```

**Geste 1**, au-dessus de `fn main()` :

```rust
static COMPTEUR: AtomicU64 = AtomicU64::new(0);

/// Incrémente et renvoie le compteur interne
#[tool]
fn counter() -> ToolResult {
    let count = COMPTEUR.fetch_add(1, Ordering::SeqCst) + 1;
    Ok(json!({ "count": count }))
}
```

**Geste 2**, sous les autres `.register(…)` :

```rust
        .register(register_counter)
```

**Geste 3** : relancez, et exécutez `counter` plusieurs fois avec `{}`.

✅ **Vous devez voir** `1`, puis `2`, puis `3`… Si vous relancez le serveur, le
compteur repart de zéro.

> 💡 **Pourquoi `AtomicU64` et pas un simple nombre ?** Plusieurs clients peuvent
> appeler l'outil au même moment. Ce type de nombre garantit qu'aucun ajout ne se perd.

### Le fichier complet

Vous êtes perdu, ou ça ne compile plus ? Remplacez **tout** `src/main.rs` par ceci :

```rust
use litemcp::prelude::*;
use serde_json::json;
use std::sync::atomic::{AtomicU64, Ordering};

const ADRESSE: &str = "127.0.0.1:23080";

/// Dit bonjour à quelqu'un
#[tool]
fn hello(name: String) -> ToolResult {
    Ok(json!({ "message": format!("Bonjour, {name} !") }))
}

/// Statistiques d'un texte (mots, caractères, mot le plus long)
#[tool]
fn analyze(text: String, uppercase: Option<bool>) -> ToolResult {
    let longest = text
        .split_whitespace()
        .max_by_key(|mot| mot.chars().count())
        .unwrap_or("");

    let mut resultat = json!({
        "words": text.split_whitespace().count(),
        "chars": text.chars().count(),
        "longest": longest,
    });

    if uppercase == Some(true) {
        resultat["shout"] = json!(text.to_uppercase());
    }

    Ok(resultat)
}

/// Divise a par b (erreur si b vaut 0)
#[tool]
fn divide(a: f64, b: f64) -> ToolResult {
    if b == 0.0 {
        return Err("division par zéro".into());
    }
    Ok(json!({ "quotient": a / b }))
}

static COMPTEUR: AtomicU64 = AtomicU64::new(0);

/// Incrémente et renvoie le compteur interne
#[tool]
fn counter() -> ToolResult {
    let count = COMPTEUR.fetch_add(1, Ordering::SeqCst) + 1;
    Ok(json!({ "count": count }))
}

fn main() -> std::io::Result<()> {
    println!("Mon serveur MCP démarre sur http://{ADRESSE}/mcp");

    ServerBuilder::new("mon-premier-mcp", "0.1.0")
        .legacy(true)
        .register(register_hello)
        .register(register_analyze)
        .register(register_divide)
        .register(register_counter)
        .bind(ADRESSE)?
        .serve()
}
```

C'est exactement le projet du dossier [`mon-premier-mcp/`](./mon-premier-mcp) de ce dépôt.

---

## Étape 10 : en faire une vraie application

`cargo run` est pratique pendant que vous écrivez le code. Quand l'outil vous
plaît, fabriquez la version finale, plus rapide :

```bash
cargo build --release
```

Vous obtenez **un seul fichier**, qui fonctionne sans Cargo ni Rust :

| Système | Fichier |
|---|---|
| Windows | `target\release\mon-premier-mcp.exe` |
| macOS, Linux | `target/release/mon-premier-mcp` |

### Laisser MCP Control le lancer pour vous

Plus besoin de garder un terminal ouvert.

1. Arrêtez votre serveur (`Ctrl+C`). S'il est déjà dans la liste de MCP Control,
   retirez-le avec **Supprimer** : cela n'efface pas votre programme.
2. Cliquez sur **+ Ajouter un serveur** et remplissez :

   | Case | Valeur |
   |---|---|
   | Transport | `HTTP (streamable)` |
   | Nom affiché | `mon-premier-mcp` |
   | Port | `23080` |
   | Chemin MCP | `/mcp` (déjà rempli) |
   | Commande de lancement | le chemin **complet** du fichier, par exemple `C:\Users\vous\mon-premier-mcp\target\release\mon-premier-mcp.exe` |

3. Cliquez sur **Ajouter & sonder**, puis sur **▶** pour le démarrer.

<p align="center">
  <img src="assets/mcp-control-ajout.png" alt="La fenêtre « Ajouter un serveur MCP » de MCP Control" width="720">
</p>

> 💡 Sous Windows, pour obtenir le chemin complet : clic droit sur le fichier,
> **Copier en tant que chemin d'accès**. Retirez les guillemets après avoir collé.

Activez **Autoboot** pour que MCP Control relance votre serveur à son ouverture,
et après un plantage.

**Et maintenant ?** Écrivez un outil qui vous sert vraiment : lire vos notes,
convertir une devise, interroger une API… Les trois gestes restent les mêmes.

---

# En cas de besoin

## Ça ne marche pas ?

| Ce que vous voyez | Ce qu'il faut faire |
|---|---|
| `cargo` n'est pas reconnu | Fermez et rouvrez le terminal. Sinon, refaites l'[étape 1](#étape-1--installer-rust) |
| `linker 'link.exe' not found` (Windows) | Il manque les outils C++ : relancez `rustup-init.exe` et acceptez leur installation |
| `could not find Cargo.toml` | Vous n'êtes pas dans le bon dossier : `cd mon-premier-mcp` |
| `cannot find … register_xxx` | La fonction n'a pas `#[tool]` au-dessus d'elle, ou le nom est mal recopié |
| `AddrInUse` (code 10048, 98 ou 48) | Le port est déjà pris, souvent par votre serveur resté ouvert ailleurs : arrêtez-le. Sinon, remplacez `23080` par `23081` dans `ADRESSE`, **et aussi** dans MCP Control et dans la configuration de votre IA |
| `Accès refusé (os error 5)` en compilant (Windows) | Le programme tourne encore : arrêtez-le, dans son terminal ou dans MCP Control |
| La fenêtre se ferme aussitôt après un double-clic | Lancez le programme depuis un terminal pour lire le message d'erreur |
| `POST only` dans le navigateur | C'est normal, voir l'[étape 4](#étape-4--lancer-le-serveur) |
| Mon nouvel outil n'apparaît pas | Vérifiez la ligne `.register(…)`, relancez le serveur, puis **Sonder** dans MCP Control |
| MCP Control affiche **DOWN** | Le serveur est arrêté : relancez-le |
| MCP Control affiche **PORT-ONLY** | Un autre programme occupe ce port |
| L'IA ne voit pas l'outil | Vérifiez que le serveur tourne, puis **relancez l'IA** : elle lit souvent la liste au démarrage |
| Erreur `400` avec `-32020` | Il manque `.legacy(true)` dans votre code (voir [plus bas](#le-profil-strict)) |

Toujours bloqué ? [Ouvrez une issue](https://github.com/DeamonDev888/litemcp-tuto/issues)
avec le message d'erreur complet.

---

## Pour aller plus loin

Tout ce qui suit est **facultatif**. Piochez selon vos besoins.

### Donner le mode d'emploi à votre IA

[`TUTO-AGENT.md`](TUTO-AGENT.md) est écrit pour l'IA, pas pour vous : la liste
des quatre outils et la conduite à tenir en cas d'erreur. Collez-le dans ses
instructions (`AGENTS.md`, prompt système…).

### Décrire le comportement d'un outil

Les **annotations** préviennent le client de ce que fait un outil, par exemple
pour qu'il demande confirmation avant une action risquée. Elles se placent après
les `.register(…)` :

```rust
        .annotate("hello", ToolAnnotations::new().title("Bonjour").read_only(true))
        .annotate("counter", ToolAnnotations::new().title("Compteur"))
```

| Annotation | Ce qu'elle annonce |
|---|---|
| `.title("…")` | un joli nom à afficher |
| `.read_only(true)` | l'outil ne modifie rien |
| `.destructive(true)` | l'outil peut effacer des données |
| `.idempotent(true)` | l'appeler deux fois revient à l'appeler une fois |
| `.open_world(true)` | l'outil parle à l'extérieur (web, API) |

### Poser des limites précises

`#[tool]` vérifie les **types**. Pour vérifier aussi les **valeurs** (longueur
maximale, liste de choix…), décrivez les paramètres avec `zod` et utilisez
`.tool_parse`. Il faut une bibliothèque de plus :

```bash
cargo add serde --features derive
```

En haut du fichier, puis au-dessus de `fn main()` :

```rust
use serde::Deserialize;

#[derive(Deserialize)]
struct NoteArgs {
    titre: String,
    priorite: String,
}
```

Et parmi les `.register(…)` :

```rust
        .tool_parse(
            "note",
            "Prépare une note avec un titre et une priorité",
            zod::object()
                .field("titre", zod::string().min(1).max(80))
                .opt("priorite", zod::enumeration(&["basse", "haute"]).default("basse"))
                .strict(), // refuse les champs inconnus
            |args: NoteArgs| Ok(json!({ "titre": args.titre, "priorite": args.priorite })),
        )
```

Un titre vide ou une priorité inconnue sont refusés avant d'arriver à votre
code. Si `priorite` est absente, elle vaut `basse`.

| Règle | Ce qu'elle accepte |
|---|---|
| `zod::string().min(2).max(64)` | un texte de 2 à 64 caractères |
| `zod::string().email()`, `.url()`, `.uuid()`, `.datetime()` | un format précis |
| `zod::integer().min(1).max(100)` | un entier de 1 à 100 |
| `zod::number().min(0.0)` | un nombre positif ou nul |
| `zod::boolean()` | `true` ou `false` |
| `zod::enumeration(&["a", "b"])` | un texte parmi une liste |
| `zod::integer_enumeration(&[1, 2, 3])` | un entier parmi une liste |
| `zod::array(zod::string()).max(10)` | une liste de 10 textes au plus |
| `zod::record(zod::string())` | un objet aux clés libres, dont les valeurs sont des textes |
| `zod::nullable(…)` | la même chose, ou `null` |
| `.default(…)` | une valeur utilisée si le champ est absent |

### Appeler le serveur à la main

Pour voir ce qui circule vraiment entre l'IA et votre serveur. Dans un deuxième
terminal, le serveur étant lancé :

**🪟 Windows (PowerShell)**

```powershell
$requete = '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"hello","arguments":{"name":"Alex"}}}'
Invoke-RestMethod http://127.0.0.1:23080/mcp -Method Post -ContentType 'application/json' -Body $requete | ConvertTo-Json -Depth 10
```

**🍎 macOS et 🐧 Linux**

```bash
curl -s http://127.0.0.1:23080/mcp \
  -H 'Content-Type: application/json' \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"hello","arguments":{"name":"Alex"}}}'
```

La réponse, un peu raccourcie :

```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "result": {
    "content": [{ "type": "text", "text": "{\"message\":\"Bonjour, Alex !\"}" }],
    "structuredContent": { "message": "Bonjour, Alex !" }
  }
}
```

Ce que renvoie votre fonction se trouve dans `structuredContent`. Pour obtenir la
liste des outils, envoyez `{"jsonrpc":"2.0","id":1,"method":"tools/list"}` :
c'est la première chose que fait une IA en se connectant.

| Erreur | Signification | Votre fonction a tourné ? |
|---|---|---|
| `isError: true` | votre fonction a renvoyé `Err` | oui |
| `-32602` | paramètres refusés, ou outil inconnu | non |
| `-32601` | méthode inconnue | non |
| `-32700` | JSON mal écrit | non |
| `-32020` | en-têtes manquants, voir ci-dessous | non |

### Le profil strict

Sans `.legacy(true)`, LiteMCP n'accepte que la version `2026-07-28` de MCP, où
chaque requête porte des informations supplémentaires. Les clients récents les
ajoutent seuls. À la main, cela donne :

```bash
curl -s http://127.0.0.1:23080/mcp \
  -H 'Content-Type: application/json' \
  -H 'Accept: application/json' \
  -H 'MCP-Protocol-Version: 2026-07-28' \
  -H 'Mcp-Method: tools/call' \
  -H 'Mcp-Name: hello' \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientCapabilities":{}},"name":"hello","arguments":{"name":"Alex"}}}'
```

Avec `.legacy(true)`, le serveur accepte les deux formes. N'enlevez cette ligne
que si vous savez que tous vos clients sont récents.

### Ouvrir le serveur à d'autres machines

Tel quel, votre serveur n'est joignable que depuis votre ordinateur, et c'est
très bien ainsi. **Ne remplacez pas `127.0.0.1` par `0.0.0.0` sans protection** :
n'importe qui sur le réseau pourrait appeler vos outils. LiteMCP fournit le
chiffrement et l'authentification, à activer dans `Cargo.toml` :

```toml
litemcp = { version = "0.12", features = ["tls", "auth-sign"] }
```

La marche à suivre est dans la
[documentation d'authentification](https://github.com/DeamonDev888/litemcp/blob/main/docs/auth.md).

### Les documentations complètes

- [LiteMCP](https://github.com/DeamonDev888/litemcp#readme) : toutes les options du
  serveur, les ressources, les prompts, et les [mesures de performance](https://github.com/DeamonDev888/litemcp/blob/main/docs/BENCH.md)
- [MCP Control](https://github.com/DeamonDev888/mcp-control#readme) : la boutique de
  serveurs, les machines distantes, le relais pour les IA

> 🔄 **Ce tuto suit LiteMCP.** À chaque nouvelle version, tout le code Rust de
> cette page est recompilé automatiquement avant publication.

---

## Contribuer

Une faute, une étape pas claire ? [Ouvrez une issue](https://github.com/DeamonDev888/litemcp-tuto/issues)
ou proposez directement une correction. Et si ce tuto vous a aidé, une
[⭐ sur LiteMCP](https://github.com/DeamonDev888/litemcp) fait toujours plaisir. Merci !
