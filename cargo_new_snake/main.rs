use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAltScreen, LeaveAltScreen, Clear, ClearType},
    style::{SetForegroundColor, Color, Print, ResetColor},
    cursor::{MoveTo, Show, Hide},
};
use std::io::{self, Stdout};
use std::time::Duration;
use std::collections::VecDeque;
use rand::Rng;

/// Posición en el tablero
#[derive(Clone, PartialEq)]
struct Pos {
    x: i32,
    y: i32,
}

/// Direcciones de movimiento
#[derive(Clone, PartialEq)]
enum Dir {
    Arriba,
    Abajo,
    Izquierda,
    Derecha,
}

/// Estructura principal del juego Snake
struct Snake {
    cuerpo: VecDeque<Pos>,      // Cola con cabeza al frente (push_front) y cola al final (pop_back)
    dir: Dir,                    // Dirección actual
    comida: Pos,                 // Posición de la comida
    puntaje: u32,                // Puntuación del jugador
    ancho: i32,                  // Ancho del tablero
    alto: i32,                   // Alto del tablero
    vivo: bool,                  // Estado del juego
}

impl Snake {
    /// Crear una nueva serpiente con 3 segmentos en el centro
    fn nuevo(ancho: i32, alto: i32) -> Self {
        let centro_x = ancho / 2;
        let centro_y = alto / 2;

        // Inicializar serpiente de 3 segmentos (cabeza al frente)
        let mut cuerpo = VecDeque::new();
        cuerpo.push_front(Pos { x: centro_x, y: centro_y });
        cuerpo.push_front(Pos { x: centro_x - 1, y: centro_y });
        cuerpo.push_front(Pos { x: centro_x - 2, y: centro_y });

        // Generar comida en posición aleatoria
        let comida = Self::generar_comida(ancho, alto, &cuerpo);

        Snake {
            cuerpo,
            dir: Dir::Derecha,
            comida,
            puntaje: 0,
            ancho,
            alto,
            vivo: true,
        }
    }

    /// Generar una nueva comida en posición aleatoria (no en el cuerpo)
    fn generar_comida(ancho: i32, alto: i32, cuerpo: &VecDeque<Pos>) -> Pos {
        let mut rng = rand::thread_rng();
        loop {
            let x = rng.gen_range(1..ancho - 1);
            let y = rng.gen_range(1..alto - 1);
            let nueva_pos = Pos { x, y };
            if !cuerpo.contains(&nueva_pos) {
                return nueva_pos;
            }
        }
    }

    /// Avanzar la serpiente en la dirección actual
    fn avanzar(&mut self) {
        // Calcular la nueva cabeza según la dirección
        let cabeza_actual = self.cuerpo.front().unwrap().clone();
        let nueva_cabeza = match self.dir {
            Dir::Arriba => Pos {
                x: cabeza_actual.x,
                y: cabeza_actual.y - 1,
            },
            Dir::Abajo => Pos {
                x: cabeza_actual.x,
                y: cabeza_actual.y + 1,
            },
            Dir::Izquierda => Pos {
                x: cabeza_actual.x - 1,
                y: cabeza_actual.y,
            },
            Dir::Derecha => Pos {
                x: cabeza_actual.x + 1,
                y: cabeza_actual.y,
            },
        };

        // Verificar colisión con bordes
        if nueva_cabeza.x < 0
            || nueva_cabeza.x >= self.ancho
            || nueva_cabeza.y < 0
            || nueva_cabeza.y >= self.alto
        {
            self.vivo = false;
            return;
        }

        // Verificar colisión consigo misma
        if self.cuerpo.contains(&nueva_cabeza) {
            self.vivo = false;
            return;
        }

        // Agregar nueva cabeza
        self.cuerpo.push_front(nueva_cabeza.clone());

        // Verificar si la cabeza coincide con la comida
        if nueva_cabeza == self.comida {
            // Comida fue comida: NO eliminar cola, aumentar puntaje
            self.puntaje += 1;
            self.comida = Self::generar_comida(self.ancho, self.alto, &self.cuerpo);
        } else {
            // No hubo colisión con comida: eliminar cola (movimiento normal)
            self.cuerpo.pop_back();
        }
    }

    /// Dibujar el juego en pantalla
    fn dibujar(&self, stdout: &mut Stdout) -> io::Result<()> {
        // Limpiar pantalla
        execute!(stdout, Clear(ClearType::All))?;

        // Mostrar puntaje
        execute!(
            stdout,
            MoveTo(0, 0),
            SetForegroundColor(Color::Yellow),
            Print(format!("Puntaje: {}", self.puntaje)),
            ResetColor
        )?;

        // Dibujar borde superior
        execute!(stdout, MoveTo(0, 1))?;
        for _ in 0..self.ancho {
            execute!(stdout, Print("#"))?;
        }

        // Dibujar contenido del tablero
        for y in 1..self.alto - 1 {
            execute!(stdout, MoveTo(0, (y + 1) as u16))?;
            execute!(stdout, Print("#"))?; // Borde izquierdo

            // Dibujar posiciones internas
            for x in 1..self.ancho - 1 {
                let pos = Pos { x, y };

                if let Some(cabeza) = self.cuerpo.front() {
                    if pos == *cabeza {
                        execute!(
                            stdout,
                            MoveTo(x as u16, (y + 1) as u16),
                            SetForegroundColor(Color::Green),
                            Print("@"),
                            ResetColor
                        )?;
                        continue;
                    }
                }

                if self.cuerpo.contains(&pos) {
                    execute!(
                        stdout,
                        MoveTo(x as u16, (y + 1) as u16),
                        SetForegroundColor(Color::Green),
                        Print("O"),
                        ResetColor
                    )?;
                    continue;
                }

                if pos == self.comida {
                    execute!(
                        stdout,
                        MoveTo(x as u16, (y + 1) as u16),
                        SetForegroundColor(Color::Red),
                        Print("*"),
                        ResetColor
                    )?;
                    continue;
                }

                execute!(stdout, MoveTo(x as u16, (y + 1) as u16), Print(" "))?;
            }

            execute!(stdout, Print("#"))?; // Borde derecho
        }

        // Dibujar borde inferior
        execute!(stdout, MoveTo(0, (self.alto) as u16))?;
        for _ in 0..self.ancho {
            execute!(stdout, Print("#"))?;
        }

        Ok(())
    }
}

fn main() -> io::Result<()> {
    // Activar raw mode
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAltScreen, Hide)?;

    // Dimensiones del tablero
    let ancho = 40;
    let alto = 20;

    // Crear instancia del juego
    let mut snake = Snake::nuevo(ancho, alto);

    // Tempo del juego (150ms)
    let frame_duration = Duration::from_millis(150);
    let mut last_update = std::time::Instant::now();

    // Loop principal
    loop {
        // Procesar eventos
        if event::poll(Duration::ZERO)? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') => break,
                    KeyCode::Up => {
                        // No permitir invertir: si va Abajo, no puede ir Arriba
                        if snake.dir != Dir::Abajo {
                            snake.dir = Dir::Arriba;
                        }
                    }
                    KeyCode::Down => {
                        if snake.dir != Dir::Arriba {
                            snake.dir = Dir::Abajo;
                        }
                    }
                    KeyCode::Left => {
                        if snake.dir != Dir::Derecha {
                            snake.dir = Dir::Izquierda;
                        }
                    }
                    KeyCode::Right => {
                        if snake.dir != Dir::Izquierda {
                            snake.dir = Dir::Derecha;
                        }
                    }
                    _ => {}
                }
            }
        }

        // Actualizar juego cada 150ms
        if last_update.elapsed() >= frame_duration {
            snake.avanzar();
            snake.dibujar(&mut stdout)?;
            last_update = std::time::Instant::now();

            // Si la serpiente murió, mostrar Game Over
            if !snake.vivo {
                execute!(
                    stdout,
                    MoveTo(0, (snake.alto + 2) as u16),
                    SetForegroundColor(Color::Red),
                    Print(format!("¡GAME OVER! Puntaje final: {}", snake.puntaje)),
                    ResetColor
                )?;
                // Esperar un poco antes de salir
                std::thread::sleep(Duration::from_secs(2));
                break;
            }
        }

        // Pequeña pausa para no consumir 100% CPU
        std::thread::sleep(Duration::from_millis(10));
    }

    // Desactivar raw mode y limpiar
    execute!(stdout, LeaveAltScreen, Show)?;
    disable_raw_mode()?;
    println!("¡Gracias por jugar!");

    Ok(())
}
