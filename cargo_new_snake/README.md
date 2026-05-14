# 🐍 Snake Game en Rust

Un juego clásico de Snake desarrollado en Rust usando la librería `crossterm` para control de terminal.

## Características

- 🎮 Juego Snake completamente funcional en terminal
- 🟢 Serpiente de 3 segmentos iniciales
- 🍎 Comida generada aleatoriamente
- 📊 Sistema de puntuación
- ⚡ Velocidad controlada (150ms por frame)
- 🛑 Detección de colisiones con bordes y con sí misma
- 🎨 Colores en terminal (verde para serpiente, rojo para comida, amarillo para puntaje)

## Estructura del Código

### Estructuras de Datos

- **`Pos`**: Representa una posición (x, y) en el tablero
- **`Dir`**: Enumeración para las 4 direcciones posibles (Arriba, Abajo, Izquierda, Derecha)
- **`Snake`**: Estructura principal que contiene:
  - `cuerpo`: VecDeque para acceso O(1) a cabeza y cola
  - `dir`: Dirección actual
  - `comida`: Posición de la comida
  - `puntaje`: Puntuación del jugador
  - `ancho`/`alto`: Dimensiones del tablero
  - `vivo`: Estado del juego

### Métodos Principales

#### `fn nuevo(ancho: i32, alto: i32) -> Self`
- Crea una serpiente nueva con 3 segmentos en el centro
- Dirección inicial: Derecha
- Comida en posición aleatoria

#### `fn avanzar(&mut self)`
- Calcula la nueva cabeza según la dirección
- Verifica colisiones:
  - Con bordes → Game Over
  - Con el cuerpo → Game Over
  - Con la comida → Aumenta puntaje y genera nueva comida (no elimina cola)
  - Sin colisión → Elimina cola (movimiento normal)

#### `fn dibujar(&self, stdout: &mut Stdout) -> io::Result<()>`
- Dibuja el tablero completo
- Borde con `#`
- Cabeza con `@` (verde)
- Cuerpo con `O` (verde)
- Comida con `*` (roja)
- Puntaje en amarillo

#### `fn generar_comida(...) -> Pos`
- Genera una comida en posición aleatoria que no esté en el cuerpo

## Compilación y Ejecución

### Requisitos
- Rust 1.70+ (cualquier versión reciente funciona)
- Windows, macOS o Linux

### Compilación

```bash
# Compilar en modo debug
cargo build

# Compilar en modo release (más rápido)
cargo build --release

# Ejecutar directamente
cargo run --release
```

## Controles

- **Flechas arriba/abajo/izquierda/derecha**: Mover la serpiente
- **Q**: Salir del juego

### Notas sobre Controles

- La serpiente no puede invertir su dirección (seguridad)
  - Si va a la derecha, no puede ir a la izquierda inmediatamente
  - Si va hacia arriba, no puede ir hacia abajo inmediatamente
  - Esto previene que la serpiente se coma a sí misma accidentalmente

## Buenas Prácticas Implementadas

1. **VecDeque para la serpiente**: Operaciones O(1) en ambos extremos (`push_front` y `pop_back`)
2. **Validación de direcciones inversas**: Previene movimientos suicidas
3. **Generación segura de comida**: Se asegura de no generar comida dentro del cuerpo
4. **Control de FPS**: Frame duration de 150ms para gameplay suave
5. **Comentarios en español**: Todo el código está comentado para principiantes

## Detalles Técnicos

- **Tempo de juego**: 150ms por frame (aproximadamente 6-7 FPS)
- **Tamaño del tablero**: 40x20 caracteres
- **Eventos no-bloqueantes**: El juego lee entrada sin bloquear el loop principal
- **Raw mode**: Terminal en modo raw para captura de teclas inmediata

## Expansiones Futuras

Posibles mejoras al juego:
- Diferentes niveles de dificultad
- Power-ups especiales
- Obstáculos
- Sistema de puntuación con record personal
- Sonidos (requeriría librería de audio)
- Menú de inicio

---

¡Disfruta jugando! 🎮
