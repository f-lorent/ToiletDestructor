# Contexte

Le jeu se déroule au sein de l'ESEO au niveau de l'accueil du site.

Le jeu est sur le principe d'un chasseur et d'un chassé. Le joueur incarne le chassé et son but est de toucher les
toilettes puis d'arriver à s'enfuir sans se faire toucher par le chasseur.

# Controle

Le controle du personnage se fait à l'aide des flèches directionnelles. 

# Limites du jeu

Le jeu utilise un alorithme de rechercher extremement sommaire:

L'algorithme calcule la valeur aboslue des différences entre les positions x et y des deux personnages puis indique l'orientation. Dans une carte entièrement ouverte cette approche est fonctionnelle.

Cependant, dans le cas d'obstacles on peut arriver à la situation où le chasseur reste bloqué.

# Utilisation de l'IA

Le fichier maps.rs a été entierement développé par l'IA agentique (Mistral vibe + GLM) afin de donner des fonctions pouvant être appelées pour l'implémentation

L'IA générative en version web a été utilisé pour de l'aide, du debug ou des refactorisations dans certains cas.
