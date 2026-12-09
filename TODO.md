# TODO DU PROJET HUMANGL

* **I.** Remettre en forme le projet vulkanalia pour accueillir HumanGl
* **II.** Créer des modèles a partir d'une fonction et setup les membres.
 A. Bones
 B. Skeleton
 C. Verifications
* **III.** Rebdre Graphique le Skeelton
* **IV.** Préparer la Mutant Stack (Matrice Stack).
* **V.** Ajouter une interface de modification des modèles.
* **VI.** Finitions

## I. Remettre en forme vulkanalia -> tcros

* Ajouter une sortie propre avec echap ✅
* ~~Gérer l'affichage d'une fenêtre vide sans erreurs.~~
* Supprimer la gestion des textures ✅

## II. Créer des modèles à partir d'une focntion -> tcros

### A. Bones

* Créer une structure ~"Membre"~ "Bone" -> ObjModel, ~~points d'accroche~~ matrice transformation homogène ✅
* Modifier ObjModel pour l'optimiser pour les Bones ✅
  * Le sujet stipule de créer une box en 1x1x1 que l'on transforme ensuite, plus d'objModel par Bone.✅
* fonction qui crée un modèle à partir de sa taille (l, `L, h) ✅
* ~fonction qui accroche ce modèle à un autre objet/position de départ.~

> Le pivot et la transformation se fait maintenant au niveau du calcul avec la matrice stack.

### B. Skeleton

* Créer une structure "Skeleton" -> Vecteur de struct Bone.✅
* Ajouter la fonction Human -> Skeleton de 10 bones : Head, Torso, 2 arms (with 1 upper arm and forearm), 2 legs (thigh + lower part)✅

### C. Vérif all

* Ajouter les fonctions utilitaires de Bones et Skeleton✅
  * Ajout d'un builder pour les os ✅
* ~fonction qui permet de resize l'objModel ?~

> Non nécessaire, l'objet peut se resize grace à `scale()` appliqué à la ~matrice transformation de l'os~ au vecteur dimension de l'os

* Changement du Bone => Plus de matrice4 générale mais juste les dimension, la rotation et le point pivot sous forme de vec3.✅
* Determiner où placer le point Pivot✅
* Ajout important de dernière minute : ON UTILISE PLUS LES ID DES BONES MAIS LEUR POSITION DANS LE VECTEUR SKELETON✅

## **III.** Rendre Graphique le skeleton -> tcros

* Supprimer la gestion des modèles par fichier local✅
* Ajouter le skeleton comme objet à render : l'app contient 1 skeleton qui ensuite render tous ses bones✅

> Précision : on load un model de `BoxMesh`, on draw ensuite plusieurs copie de ce box pour chaque os.

* possibilité d'afficher plusieurs ~models~ Bone.✅
* Ajouter le ~model skeleton à la swapchain~ skeleton et ses os à l'App afin de draw chacun d'entres eux en passant par le `update_secondary_buffer`.✅

## **IV.** Préparer la Mutant Stack (Matrice Stack) -> nbacconn et tcros

* Créer une matrice stack afin de déterminer les positions de points d'accroche entre les membres✅ (nbacconn)
* fonction permettant de déplacer un membre "enfant". Devra modifier aussi les membres "parents"
* fonction qui fait une translation entre 2 points✅
  * Formula : T⁻¹RT, On fait une translation du bone a partir de l'origin, on applique la rotation puis on réapplique la translation.✅

## **V.** Ajouter une interface de modification des modèles -> nbacconn

* Set up le back de l'interface utilisateur ✅
  * creation de nouvelle pipeline, command buffer, etc...✅
  * creation de nouveaux shaders✅
  * Compilation auto des shaders dans le ```compile.sh```✅
* Set up l'ui à notre goût ✅
* Rendre les variables codé en dur en tant que mut, utilisé par l'interface.✅
* afficher un menu✅
* ~~rendre selectionnable les objets afin de les modifier~~

 > Hors du scop du projet

* ~~Pouvoir sauvegarder des points du personnage afin de lui attribuer un mouvement.~~

 > Hors du scop du projet

* ~~Il faudrait pouvoir enregistrer une série de mouvements afin de permettre de les rejouer!!~~

 > Hors du scop du projet

* Régler les bugs :
  * Affichage étrange lors du changement de fenêtre entre les bones (vu sur tcros pc portable) ✅
  * lors d'un appuie long avec la souris du pad, la fenetre d'un bone se resize tte seule.✅
* Mettre des Validations Layers / Sorties d'erreurs pour repérer les bugs (...? comme tu veux après c'est toi le boss)

## **VI.** Les Animations (tcros)

* Je pense perso (tcros) a un fichier externe qu'on lit pour effectuer l'animation.✅
* Ajouter des états généraux `AnimationState` en enum(Idle, Walking, Jumping, SixSevening, FortniteDancing)✅
  * Préparer une interpolation d'état (transition smooth entre deux états) afin d'empêcher de la "téléortation" des membres✅
  * ~~Les mouvement de base risque d'être rigide, peut être ajouter une fonction de "easing" pour une acceleration et décélération entre les étapes du mouvement.~~ -> C'est toujours le cas mais ce n'est pas nécessaire à faire.
  > Un bonus intéressant mais pas nécessaire
* ~Déterminer combien de temps prends une transformation afin d'établir une durée d'animation~ (ou alors boucler l'anim ?) La durée d'une animation est indépendante de sa transformation donc rien besoin de faire✅
  * ~A faire avec `time_elapsed` probablement~ il a fallu calculer la last_frame a chaque update afin d'avoir un dt.✅
* Ajout de structure Animation + Traits afin de transformer au bon vouloir✅
  * Struct animator = Rend le Skeleton animable✅
  * Trait Animate = Rend le skeleton animable ! fonctionne seulement avec un champ Animator dans le skeleton✅
  * ~~Enum AnimationState = Type d'animation du Skeleton~~ -> Seulement la struct animationclip est utile
  * ~~Trait~~ -> Struct AnimationClip = Trait pour l'enum AnimationState, récupère la durée.✅
* Ajout gestion fichier d'animation (sous RON, il faut le Parser).✅
  * J'ai ajouter en bonus la possibilité de charger toutes les anims d'un dossier
* Ajout d'une fonciton update qui calcule la rotation qu'effectue les Bones à un instant t✅

### Propositions d'ajout

* Pouvoir modifier la vitesse d'une animation ?✅
* Ajouter une donnée temporelle pour une précision accrue des animations (à voir plus tard)✅
* Préparer des points précis d'étapes pour les animations (voir avec l'interface ?)
* ~~Ajouter une BoxDyn<> pour l'app afin de render n'importe quel model possedant une animation.~~

> On utilise mainentnat une HashMap de Body3D pour afficher n'importe quel modèle

## **VII.** Finitions

* ~~Remettre le code bien dans des dossiers (vulkan par exemple) (-on fera pas)~~
* Camera :
  * Ajotuer un scroll de caméra par la souris (tcros)✅
  * J'ai ajouté une structure camera qui permet de mettre un target (Point3), de calculer le pitch et le yaw (Deg)✅
  * ~~Ajouter le zoom/dezoom avec la molette si on veut (pas compliquer)~~
  > Non nécessaire pour le projet
  * ~~Ajouter le déplacement total (wasd + ctrl + space) pour se mouvoir sur tous les axes (a voi vu qu'on va pas forcément proposer la création d'animation? )(on ne fera pas)~~
  > Hors du scop du projet
* ~~Modifier la structure Human afin d'avoir une plus grande latitude dans la création d'humain (?.. pas sur).~~

> Fait par extension avec le parsing de squelettes en .ron

* Adapter le main a winit 0.30 ✅
* Interface :
  * Bones barre de tache :
   1. s'enlève dès que la souris n'est plus dessus.✅
   2. Faire comprendre qu'il s'agit d'un bouton.✅
   3. mettre le paramètre a gauche✅
  * Bone : redimensionnement min et max pour le champ couleur. (trop grand quand la fenêtre est grande)✅
  * Bone fenetre : mettre un bouton Reset par champ (dimension/couleur/global)✅
  * Dimension Bone : préciser le nom des champs.✅
  * Mettre des raccourcis pour lancer les options (i.e : option bones/anim) etc...✅
* ~~Changer l'image de l'app (favicon) (on fera pas)~~

> Pas nécessaire

* Tester les edges cases (suppression de fichier anim, resources, tester en profondeur lk'interfac...)✅
* Nettoyer ce qui est inutilisé (resoures par exemple)✅
* Animation :
  * AJouter la possibilité de changer la position dans l'espace du Bone 0 (Torso) afin de simuler un Jump notamment (fait avec la variable root du fichier d'animation)✅
* Skeleton :
  * Ajouter la possibilité de load un skeleton depuis un fichier pour load des squelettes plus impressionnant✅
  * afin de rendre le projet plus versatile, modifier la struct Human -> Body3D.✅
* La lecture des animations et de skeleton se fait maitnenant grâce à une architecture approprié (tout est rassemblé dans undossier de la créature)✅
* Remplir le README
* Empoehcer les cas de panic du programme (avec des fichiers malformés par exemple).✅

## **INFO**

* watch -n1 "grep VmRSS /proc/$(pidof humangl)/status"  pour tester la mise en VRAM du projet, pour les fuites mémoires.
