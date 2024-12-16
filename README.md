# 🌟 Ray Tracer - Générateur d'images 3D en 2D

Bienvenue dans le projet **Ray Tracer**, un programme simple qui utilise le concept du lancer de rayons (*ray tracing*) pour générer des images en 3D converties en 2D. Ce projet est écrit en **Rust** et produit des fichiers image au format `.ppm`.

---

## 🖼️ Résultat attendu

Voici un exemple d'image générée par le Ray Tracer, montrant une sphère avec ombrage :  

![Exemple d'image générée](./raytrace.png)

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


## 🛠️ Documentation
Voici comment créer les différents objets dans la scène.

### Plan
```
    let ground_material = Rc::new(Lambertian::new(Color::new(0.5, 0.5, 0.5)));
    world.add(Box::new(Sphere::new(
        Point3::new(0.0, -1000.0, 0.0),
        1000.0,
        ground_material,
    )));
```

### Sphère
```
    let sphere_material = Rc::new(Lambertian::new(Color::new(0.8,0.3,0.3)));
    let sphere = Sphere::new(Point3::new(0.0, 1.5, 0.0), 1.0, sphere_material);
    world.add(Box::new(sphere));
```

### Cube
```
    let cube_material = Rc::new(Lambertian::new(Color::new(0.8, 0.3, 0.3)));
    let cube = Cube::new(
        Point3::new(-1.0, 1.0, 0.0),
        Point3::new(1.0, 3.0, 2.0),
        cube_material,
    );
    world.add(Box::new(cube));
```

### Cylindre
```
    let cylinder_material = Rc::new(Metal::new(Color::new(0.9, 0.1, 0.1), 0.0));
    let cylinder = Cylinder::new(Point3::new(0.0, 0.0, 0.0), 1.5, 0.5, cylinder_material);
    world.add(Box::new(cylinder));
```

### Caméra
Modifier la position de la caméra
Déplacez la caméra en ajustant son vecteur de position :
```
let camera = Camera::new(
    Point3::new(3.0, 3.0, 2.0),   // Position de la caméra
    Point3::new(0.0, 0.0, -1.0),  // Point ciblé
    Vec3::new(0.0, 1.0, 0.0),     // Vecteur "up"
    20.0,                         // Champ de vision (FOV)
    16.0 / 9.0,                   // Aspect ratio
    0.1,                          // Ouverture (aperture)
    10.0,                         // Distance focale
);
```

### Limunosité
Ajuster la luminosité
Modifiez l'intensité de la lumière en changeant ses propriétés :
```
let light_position = Point3::new(-5.0, 5.0, -5.0);
let light_intensity = 1.0; // Intensité entre 0.0 et 1.0
```
## 💡 Ressources:


[documentation rust](https://www.rust-lang.org/learn)

[Tutoriel Ray Tracing en Rust](https://the-ray-tracing-road-to-rust.vercel.app/)


## 🏆 Auteurs

[malcoulibaly](https://learn.zone01dakar.sn/git/malcoulibaly)

[sedia](https://learn.zone01dakar.sn/git/sedia)

[maolo](https://learn.zone01dakar.sn/git/maolo)

[kallgueye](https://learn.zone01dakar.sn/git/kallgueye)

[masamba](https://learn.zone01dakar.sn/git/masamba)