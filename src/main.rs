mod scene;
mod camera;
mod ray;
mod lighting;
mod renderer;
mod objects;

use scene::Scene;
use camera::Camera;
use renderer::Renderer;

fn main() {
    // Créez une scène avec des objets
    let mut scene = Scene::new();
    
    // Ajouter des objets à la scène
    scene.add_sphere((1.0, 1.0, 1.0), 1.0, (255, 0, 0)); // Sphère rouge
    scene.add_plane((0.0, -1.0, 0.0), (0.0, 1.0, 0.0), (200, 200, 200)); // Plan gris horizontal
    scene.add_cylinder((0.0, 0.0, 0.0), 1.0, 3.0, (0, 0, 255)); // Cylindre bleu
    scene.add_cube((-1.0, -1.0, -1.0), (1.0, 1.0, 1.0), (0, 255, 0)); // Cube vert

    // Configurez la caméra
    let camera = Camera::new(
        (0.0, 2.0, -5.0),    // Position de la caméra
        (0.0, 1.0, 0.0),     // Point regardé
        (0.0, 1.0, 0.0),     // Vecteur "haut"
        90.0,                // Champ de vision (FOV)
        800.0 / 600.0,       // Ratio largeur/hauteur
    );
    
    // Configurez le moteur de rendu
    let renderer = Renderer::new(800, 600);

    // Rendre l'image
    renderer.render(&scene, &camera, "output.ppm");
}
