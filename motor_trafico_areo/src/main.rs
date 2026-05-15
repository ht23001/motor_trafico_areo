#[derive(Debug, Clone)]
struct Vuelo {
    id: String,
    altitud: u32, // Este será nuestra clave (key)
}

struct Nodo {
    vuelo: Vuelo,
    izquierdo: Option<Box<Nodo>>,
    derecho: Option<Box<Nodo>>,
    altura: i32,
}

impl Nodo {
    fn nuevo(vuelo: Vuelo) -> Self {
        Nodo {
            vuelo,
            izquierdo: None,
            derecho: None,
            altura: 1,
        }
    }
}

// --- UTILIDADES DE BALANCEO (NO MODIFICAR) ---

fn obtener_altura(nodo: &Option<Box<Nodo>>) -> i32 {
    nodo.as_ref().map_or(0, |n| n.altura)
}

fn actualizar_altura(nodo: &mut Nodo) {
    nodo.altura = 1 + std::cmp::max(
        obtener_altura(&nodo.izquierdo),
        obtener_altura(&nodo.derecho),
    );
}

// el balance de un arbol es altura izquierda - altura derecha
fn obtener_balance(nodo: &Nodo) -> i32 {
    obtener_altura(&nodo.izquierdo) - obtener_altura(&nodo.derecho)
}

fn rotar_derecha(mut y: Box<Nodo>) -> Box<Nodo> {
    let mut x = y.izquierdo.take().expect("Error de radar");
    y.izquierdo = x.derecho.take();
    actualizar_altura(&mut y);
    x.derecho = Some(y);
    actualizar_altura(&mut x);
    x
}

fn rotar_izquierda(mut x: Box<Nodo>) -> Box<Nodo> {
    let mut y = x.derecho.take().expect("Error de radar");
    x.derecho = y.izquierdo.take();
    actualizar_altura(&mut x);
    y.izquierdo = Some(x);
    actualizar_altura(&mut y);
    y
}

// --- FUNCIÓN DE INSERCIÓN ---
fn insertar(nodo_opt: Option<Box<Nodo>>, vuelo: Vuelo) -> Box<Nodo> {
    let mut nodo = match nodo_opt {
        None => return Box::new(Nodo::nuevo(vuelo)),
        Some(n) => n,
    };

    // 1. Guardamos la altitud en una variable local para no perder el acceso
    // al mover el objeto 'vuelo' más adelante.
    let altitud_vuelo = vuelo.altitud;

    if altitud_vuelo < nodo.vuelo.altitud {
        nodo.izquierdo = Some(insertar(nodo.izquierdo.take(), vuelo));
    } else if altitud_vuelo > nodo.vuelo.altitud {
        nodo.derecho = Some(insertar(nodo.derecho.take(), vuelo));
    } else {
        // Si el ID ya existe, simplemente devolvemos el nodo sin hacer nada
        return nodo; 
    }

    // 2. Actualizamos altura y balance
    actualizar_altura(&mut nodo);
    let balance = obtener_balance(&nodo);

    // 3. Casos de balanceo
    // Usamos 'altitud_vuelo' que es un u32 (Copy), evitando problemas de ownership.
    
    // Caso Izquierda-Izquierda
    if balance > 1 && altitud_vuelo < nodo.izquierdo.as_ref().unwrap().vuelo.altitud {
        return rotar_derecha(nodo);
    }
    // Caso Derecha-Derecha
    if balance < -1 && altitud_vuelo > nodo.derecho.as_ref().unwrap().vuelo.altitud {
        return rotar_izquierda(nodo);
    }
    // Caso Izquierda-Derecha
    if balance > 1 && altitud_vuelo > nodo.izquierdo.as_ref().unwrap().vuelo.altitud {
        let hijo_izq = nodo.izquierdo.take().unwrap();
        nodo.izquierdo = Some(rotar_izquierda(hijo_izq));
        return rotar_derecha(nodo);
    }
    // Caso Derecha-Izquierda
    if balance < -1 && altitud_vuelo < nodo.derecho.as_ref().unwrap().vuelo.altitud {
        let hijo_der = nodo.derecho.take().unwrap();
        nodo.derecho = Some(rotar_derecha(hijo_der));
        return rotar_izquierda(nodo);
    }
    
    nodo
}

fn buscar_vuelo(nodo: &Option<Box<Nodo>>, altitud: u32) -> Option<&Vuelo> {
    //   as_ref() para convertir el Option<Box<Nodo>> en Option<&Box<Nodo>>
    match nodo.as_ref() {
        // llegamos a un camino sin salida (el vuelo no existe)
        None => None,
    
        Some(n) => {
            if altitud == n.vuelo.altitud {
                //  se encontro el vuelo
                Some(&n.vuelo)
            } else if altitud < n.vuelo.altitud {
                // buscas a la izquierda
                buscar_vuelo(&n.izquierdo, altitud)
            } else {
                // buscas a la derecha
                buscar_vuelo(&n.derecho, altitud)
            }
        }
    }
}

fn eliminar_vuelo(nodo_opt: Option<Box<Nodo>>, altitud: u32) -> Option<Box<Nodo>> {
    let mut nodo = match nodo_opt {
        None => return None, // si no existe ese avion en el radar
        Some(n) => n,
    };

    // busqueda del nodo a eliminar 
    if altitud < nodo.vuelo.altitud {
        nodo.izquierdo = eliminar_vuelo(nodo.izquierdo.take(), altitud);
    } else if altitud > nodo.vuelo.altitud {
        nodo.derecho = eliminar_vuelo(nodo.derecho.take(), altitud);
    } else {
        // si el nodo se encuntra, debemos evaluar casos de eliminacion 
        
        // Caso A y B: Un solo hijo o ninguno
        if nodo.izquierdo.is_none() {
            return nodo.derecho;
        } else if nodo.derecho.is_none() {
            return nodo.izquierdo;
        }

        // Caso C: Dos hijos
        // Buscamos el predecesor in-order (el más alto del subárbol izquierdo)
        let (nuevo_vuelo, nuevo_izq) = extraer_predecesor(nodo.izquierdo.take().unwrap());
        nodo.vuelo = nuevo_vuelo;
        nodo.izquierdo = nuevo_izq;
    }

    //  Recalcular altura y balancear 
    actualizar_altura(&mut nodo);
    let balance = obtener_balance(&nodo);

    // Re-balanceo (logica de inserción, pero basado en el balance de los hijos)
    if balance > 1 {
        if obtener_balance(nodo.izquierdo.as_ref().unwrap()) >= 0 {
            return Some(rotar_derecha(nodo)); // caso izquieda- izquierda
        } else {
            let hijo_izq = nodo.izquierdo.take().unwrap(); // caso izquierda -derecha
            nodo.izquierdo = Some(rotar_izquierda(hijo_izq));
            return Some(rotar_derecha(nodo));
        }
    }

    if balance < -1 {
        if obtener_balance(nodo.derecho.as_ref().unwrap()) <= 0 {
            return Some(rotar_izquierda(nodo)); // caso derecha-derecha
        } else {
            let hijo_der = nodo.derecho.take().unwrap(); // caso derecha-izquierda
            nodo.derecho = Some(rotar_derecha(hijo_der));
            return Some(rotar_izquierda(nodo));
        }
    }

    Some(nodo)
}

fn extraer_predecesor(mut nodo: Box<Nodo>) -> (Vuelo, Option<Box<Nodo>>) {
    match nodo.derecho.take() {
        None => (nodo.vuelo, nodo.izquierdo),
        Some(der) => {
            let (vuelo_encontrado, subarbol_derecho_actualizado) = extraer_predecesor(der);
            nodo.derecho = subarbol_derecho_actualizado;
            
            actualizar_altura(&mut nodo);
            let balance = obtener_balance(&nodo);

            if balance > 1 {
                // Cambiamos unwrap() por un manejo más seguro
                let balance_hijo = nodo.izquierdo.as_ref().map_or(0, |n| obtener_balance(n));
                
                if balance_hijo >= 0 {
                    let nodo_balanceado = rotar_derecha(nodo);
                    return (vuelo_encontrado, Some(nodo_balanceado));
                } else {
                    let hijo_izq = nodo.izquierdo.take().unwrap();
                    nodo.izquierdo = Some(rotar_izquierda(hijo_izq));
                    let nodo_balanceado = rotar_derecha(nodo);
                    return (vuelo_encontrado, Some(nodo_balanceado));
                }
            }
            (vuelo_encontrado, Some(nodo))
        }
    }
}

// opcion A
fn vuelos_en_rango(nodo: &Option<Box<Nodo>>, min: u32, max: u32) -> usize {
    let mut contador = 0;

    if let Some(n) = nodo.as_ref() {
        //  Si la altitud actual es mayor que el mínimo, 
        // podría haber más vuelos en el rango a la IZQUIERDA.
        if n.vuelo.altitud > min {
            contador += vuelos_en_rango(&n.izquierdo, min, max);
        }

        // SI EL VUELO ESTA DENTRO DEL RANGO.
        if n.vuelo.altitud >= min && n.vuelo.altitud <= max {
            contador += 1;
        }

        //  Si la altitud actual es menor que el máximo, 
        // podría haber más vuelos en el rango a la DERECHA.
        if n.vuelo.altitud < max {
            contador += vuelos_en_rango(&n.derecho, min, max);
        }
    }

    contador
}


fn main() {

    let mut radar: Option<Box<Nodo>> = None;
    
    // Simulación de entrada de vuelos
    let datos = vec![
        ("AV123", 5000), ("UA456", 3000), ("IB101", 2000),
        ("AF999", 4000), ("TA222", 3500), ("AM777", 6000),
    ];

    for (id, alt) in datos {
        let v = Vuelo { id: id.to_string(), altitud: alt };
        radar = Some(insertar(radar.take(), v));
    }

    println!("--- Radar de Control Aéreo (AVL) ---");

    // Aquí el estudiante debe invocar sus funciones de búsqueda y eliminación

    //  Búsqueda de un vuelo 
    let altitud_buscada = 4000;
    match buscar_vuelo(&radar, altitud_buscada) {
        Some(v) => println!(" Vuelo localizado: ID {} a {} pies.", v.id, v.altitud),
        None => println!(" Alerta: Vuelo a {} pies no identificado.", altitud_buscada),
    }

    //  Análisis de Proximidad (Fase 4)
    // Supongamos que hay turbulencia entre 3000 y 4500 pies
    let min_riesgo = 3000;
    let max_riesgo = 4500;
    let en_peligro = vuelos_en_rango(&radar, min_riesgo, max_riesgo);
    println!(" Alerta de Proximidad: {} aviones detectados en zona de riesgo ({}ft - {}ft).", 
             en_peligro, min_riesgo, max_riesgo);

    // Procesar Aterrizaje (Eliminación)
    println!("\n Procesando aterrizaje del vuelo UA456 (3000ft)...");
    radar = eliminar_vuelo(radar.take(), 3000);

    //  Verificación post-aterrizaje (( innecesario))
    match buscar_vuelo(&radar, 3000) {
        Some(_) => println!("Error: El vuelo sigue en el radar."),
        None => println!("Confirmado: Espacio aéreo liberado a 3000 pies."),
    }


}
