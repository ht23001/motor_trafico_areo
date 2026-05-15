### El Rol de Option::take()

 Rust no permite "punteros nulos" ni deja que un objeto se quede sin dueño.
¿Qué ocurre durante una rotación?

Cuando realizamos una rotación (Simple o Doble), necesitamos mover un subárbol completo de un padre a otro.

+  Si intentáramos asignar hijo = padre.izquierdo, Rust lanzaría un error de compilación. Esto se debe a que estaríamos intentando mover un valor fuera de una estructura que aún es su dueña, dejando al padre en un estado inválido.

La solución con .take(): En lugar de mover el valor directamente, usamos el método take() sobre  `Option<Box<Nodo>> `

+ **take()** extrae el valor contenido (e`l Box<Nodo>`) y deja un None en su lugar original de forma atómica.

 El subárbol ahora tiene un nuevo dueño temporal (la variable local en la función de rotación), y el nodo anterior queda marcado como "vaciado" de forma segura.
 Esto evita que el radar tenga "punteros colgantes" (dangling pointers). Si la rotación fallara a mitad de camino, Rust simplemente limpiaría el nodo extraído, garantizando que la memoria siempre esté bajo control.
 

### Pruebas escritorio 

#### Paso 1: Inserción de 5000, 3000, 2000

![Rotación Simple Derecha](./img/captura1.png)


*  Rotación Simple a la Derecha.
*  Desequilibrio Izquierda-Izquierda en el nodo 5000.

#### Paso 2: Inserción de 4000, 3500

![Rotación Doble](./img/captura2.png)
#### Paso 3: Estado Final del Radar (6000)

![Árbol Final](./img/captura3.png)

### `Box<Nodo>`

En Rust, el uso de `Box` es obligatorio para estructuras recursivas como un Árbol AVL por las siguientes razones:

- **Evitar el Tamaño Infinito:** Si un `Nodo` contuviera otro `Nodo` directamente, su tamaño sería infinito en tiempo de compilación. Rust necesita conocer el tamaño exacto de cada tipo para reservar espacio en el **Stack**.
    
- **Indirección (Punteros):** `Box<T>` es un puntero inteligente que mueve los datos al **Heap**. Un puntero tiene un tamaño fijo y conocido (usualmente 8 bytes en 64 bits), permitiendo que la estructura sea recursiva.
    
- **Tiempo de Compilación:** Al usar `Box`, el compilador ya no ve un nodo "dentro" de otro, sino una "dirección" hacia otro nodo. Esto permite definir el tamaño de la estructura `Nodo` de forma finita y predecible.
    

> **Resumen:** `Box` rompe la recursividad infinita transformando una inclusión directa en una referencia de tamaño fijo en memoria.