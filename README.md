## rt

Il existe deux méthodes pour rendre une scène 3D en image 2D : ``rasterization``, qui convertit les formes et figures géométriques en pixels et applique des calculs pour obtenir la couleur, les ombres, la réfraction, etc... de ces pixels. L'autre méthode s'appelle `ray tracing`  consiste à dessiner chaque pixel avec sa couleur, ses ombres, sa réfraction, sa réflexion, etc... déjà présents dès le départ.

Imaginez une caméra pointée vers une scène, et de cette caméra sortent des rayons qui rebondissent d'un objet à l'autre jusqu'à atteindre la source lumineuse (lampe, soleil, etc.). C'est ainsi que fonctionne un traceur de rayons.

Chacun `ray tracing` ces rayons peut être vu comme un pixel dans l'image capturée par la caméra. De manière récursive, le traceur de rayons calculera d'où vient la lumière dans ce pixel, ce qui permettra de donner à ce pixel une couleur avec un aspect d'ombre, un aspect de réfraction, etc.

Pour mieux comprendre comment fonctionne le lancer de rayons, il est fortement suggéré de rechercher en ligne ce sujet, car cela peut devenir assez compliqué.

Vous trouverez ci-dessous un exemple d'image que votre traceur de rayons devrait être capable de produire :

![image.png](raytrace.png)

> L'image générée inclut la réflexion, qui est l'une des fonctionnalités bonus requises. Plus d'informations ci-dessous.

### Objectives

Dans ce projet, vous devez implémenter la méthode du ray tracer afin de pouvoir restituer une image générée par ordinateur contenant quelques objets.

Lors de la construction de votre traceur de rayons, vous devez prendre en compte certains points :

- vous devez être capable de créer au moins 4 objets simples : une sphère, un cube, un plan plat et un cylindre.
-votre programme doit pouvoir modifier l'emplacement d'un objet avant de créer l'image. (Exemple : rendre une sphère avec son centre sur le point (1,1,1)).
- il faut pouvoir regarder la même scène sous différents angles en déplaçant la caméra/le point de vue.
- vous devez également mettre en œuvre une gestion simple de la lumière, qui comprend : différentes luminosités et ombres.

Comme votre traceur de rayons sera probablement un peu lent à restituer des scènes haute résolution, vous devez créer 4 images .ppm pour que les auditeurs puissent les évaluer. Les scénarios de ces 4 images que vous devez créer sont les suivants :

- une scène avec une sphère;
- une scène avec un plan plat et un cube avec une luminosité inférieure à celle de l'image de la sphère ;
- une scène avec un exemplaire de chacun des objets (un cube, une sphère, un cylindre et un plan plat) ;
- une scène comme la précédente, mais avec la caméra dans une autre position (générant ainsi la même image sous une perspective différente).

Toutes les images doivent être au format 800x600. Cependant, lors des tests, vous devez utiliser des images de résolution inférieure afin de réduire votre temps de rendu (une image de 1200x1000 peut prendre jusqu'à 40 minutes à créer). Il serait préférable d'envisager la possibilité de modifier facilement la résolution de l'image de sortie.

Un autre aspect à prendre en compte est que l'auditeur devra utiliser votre traceur de rayons, alors faites en sorte qu'il soit aussi utilisable et optimisé que possible. Vous devez fournir à l'auditeur une documentation claire.

#### Documentation

Par documentation, nous entendons l'explication du fonctionnement du ray tracer et de la manière de travailler avec lui, par exemple : comment créer un objet, comment modifier la luminosité d'une scène, etc... Après avoir lu la documentation, un nouvel utilisateur de votre ray tracer devrait pouvoir l'utiliser sans trop de devinettes.

Vous devrez créer un fichier markdown , qui devra contenir : [markdown](https://www.markdownguide.org/getting-started/)

- Explication sur les fonctionnalités de votre traceur de rayons
- Exemples de code et explications sur la façon de :
  - créer une instance de chaque objet (une sphère, un cube, un plan plat et un cylindre)
  - changer la luminosité
  - changer la position et l'angle de la caméra

### Instructions

Pour restituer des images, vous allez créer un fichier [.ppm](https://www.cs.swarthmore.edu/~soni/cs35/f13/Labs/extras/01/ppm_info.html). Un fichier .ppm se compose d'un en-tête d'image et d'un corps d'image. Exemple :

```
P3              \
4 4              > Image Header
255             /
0 0 0           \
0 0 0            \
0 0 0            |
255 0 255        |
100 0 0          |
0 255 175        |
0 0 0            |
0 0 0             > Image Body
0 0 0            |
0 0 0            |
015 175          |
0 0 0            |
255 0 255        |
0 0 0            |
0 0 0            /
255 255 255     /
```

L'en-tête de l'image se compose de trois lignes :

- le premier est le format de l'image : de quel type d'image PPM (couleurs, codage ASCII) il s'agit. P3 signifie le type Portable PixMap, vous utiliserez donc celui-ci.
- ce qui suit indique le nombre de colonnes et de lignes de pixels que l'image contiendra..
- et la troisième ligne est la valeur de couleur maximale, 255 est la valeur la plus courante puisque le code couleur RVB est très connu.

Toutes les autres lignes ci-dessous sont les valeurs RVB pour chaque pixel. Par exemple, la première ligne du corps de l'image représente un pixel noir (RVB(0,0,0) -> noir). Chaque ligne représente un pixel, en commençant par le coin supérieur gauche et en passant vers la droite. Dans ce cas, la cinquième ligne est le pixel de la première ligne de la deuxième colonne.

Ainsi, avec cela à l'esprit, vous devrez créer un algorithme qui remplit un fichier en imprimant chaque ligne. Vous pouvez utiliser la commande cargo de cette manière : `cargo run > output.ppm`. T Cela imprimera la sortie standard dans le fichier `output.ppm`.

Afin de créer les objets mentionnés précédemment, vous devrez rechercher en ligne de la documentation sur la géométrie de chacun.

### Bonus

En bonus pour ce projet vous pouvez mettre en œuvre :

- Textures sur les surfaces des objets
- Effets de réflexion et de réfraction sur les objets (les rendre brillants ou réfléchissants)
- Ajouter des particules
- Ajouter des fluides

Pensez à placer vos bonus derrière des indicateurs de ligne de commande pour atteindre un niveau de performance raisonnable défini ci-dessus. Par exemple, pour restituer des textures sur votre image, vous pouvez utiliser un indicateur -t. Sinon, les textures seront ignorées.
Ce projet vous aidera à en apprendre davantage sur :

- [Ray Tracing](<https://en.wikipedia.org/wiki/Ray_tracing_(graphics)>)
- Images générées par ordinateur (CGI)
- Algorithmes
- Géométrie et mathématiques
