# 🌟 Ray Tracer - Générateur d'images 3D en 2D

Bienvenue dans le projet **Ray Tracer**, un programme simple qui utilise le concept du lancer de rayons (*ray tracing*) pour générer des images en 3D converties en 2D. Ce projet est écrit en **Rust** et produit des fichiers image au format `.ppm`.

---

## 🖼️ Résultat attendu

Voici un exemple d'image générée par le Ray Tracer, montrant une sphère avec ombrage :  

![Exemple d'image générée](./image.png)

---

## 🚀 Fonctionnalités

- ✨ Prend en charge la génération de 4 objets simples :
  - **Sphère**
  - **Cube**
  - **Plan**
  - **Cylindre**
- 🔄 Modifie dynamiquement la position des objets.
- 🎥 Change l'angle et la position de la caméra.
- 💡 Gère la luminosité et les ombres pour un rendu réaliste.
- 📏 Génération d'images de résolution 800x600 (modifiable).

---

## 📂 Structure du Projet

```plaintext
ray_tracer/
├── src/
│   └── main.rs        
│   └── camera.rs
│   └── color.rs
│   └── cylindre.rs
│   └── common.rs
│   └── cube.rs
│   └── hittable.rs
│   └── material.rs
│   └── ray.rs
│   └── sphere.rs
│   └── vec3.rs
├──target/
│  └──debug/
│  └──release/
├──cargo.lock  
├──cargo.toml
│
└──README.md
```
## ⚙️ Instructions d'utilisation

1.Clonez le depot:

```
https://learn.zone01dakar.sn/git/malcoulibaly/rt.git
```
2.Compilez et exécutez :
```
cargo run --release
```

Visualisez l'image : Ouvrez le fichier output.ppm dans un éditeur d'images supportant le format PPM (comme GIMP ou ImageMagick).


🛠️ Documentation
Créer une sphère
Pour créer une sphère, définissez sa position et son rayon dans le code :

```
let sphere = Sphere::new(Vec3::new(0.0, 0.0, -5.0), 1.0);
```

Modifier la position de la caméra
Déplacez la caméra en ajustant son vecteur de position :
```
let camera = Camera::new(Vec3::new(0.0, 2.0, -10.0));
```

Ajuster la luminosité
Modifiez l'intensité de la lumière en changeant ses propriétés :
```
let light = Light::new(Vec3::new(5.0, 5.0, -5.0), 0.8);
```
💡 Ressources:


[documentation rust](https://www.rust-lang.org/learn)

[Tutoriel Ray Tracing en Rust](https://the-ray-tracing-road-to-rust.vercel.app/)


🏆 Auteurs

[masamba](https://learn.zone01dakar.sn/git/masamba)

[malcoulibaly](https://learn.zone01dakar.sn/git/malcoulibaly)

[sedia](https://learn.zone01dakar.sn/git/sedia)

[maolo](https://learn.zone01dakar.sn/git/maolo)

[kallgueye](https://learn.zone01dakar.sn/git/kallgueye)