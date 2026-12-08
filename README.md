# Simulador 3D em Rust

Protótipo minimalista de motor e simulador 3D desenvolvido em Rust utilizando **Glium** (OpenGL) e **nalgebra**. O projeto serve como base de estudo para arquitetura de engines em tempo real, pipeline gráfico 3D e simulação física com passo de tempo fixo.

## Funcionalidades Atuais

- **Renderização 3D com OpenGL (Glium):** pipeline básico com matrizes *Model-View-Projection* (MVP), teste de profundidade (*depth testing*) e shaders GLSL.
- **Sistema de barramento de eventos** um eventbus baseado em pub/sub com dispatch e queue.
- **Loop de Simulação em Passo Fixo:** acumulador temporal configurado a **60 Hz** (`fixed_dt = 1/60s`) com proteção contra travamentos (*max frame time* de 250 ms).
- **Cinemática Básica:** integração de Euler semi-implícito para posição, velocidade, aceleração linear e rotação angular.
- **Câmera em Primeira Pessoa:** controle de orientação (*yaw* e *pitch* com limite de ±89°) via movimento do mouse com captura de cursor.
- **Cena de Demonstração:** cubo 3D com cores distintas por face girando continuamente na origem.

## Estrutura do Projeto

```text
.
├── shaders/
│   ├── shader.vert            # Vertex shader (transformação MVP)
│   └── shader.frag            # Fragment shader (cor por vértice)
└── src/
    ├── main.rs                # Ponto de entrada da aplicação
    ├── core.rs                # App, Game, Scene, loop de eventos e entrada
    └── core/
        ├── objects.rs         # Vertex, Properties, Mesh, Camera e Object
        ├── physics_engine.rs  # Atualização cinemática em passo fixo
        ├── graphics_engine.rs # Compilação de shaders e renderização
        └── events.rs          # Eventos e eventbus
```

## Tecnologias Utilizadas

- [Rust](https://www.rust-lang.org/)
- [glium](https://github.com/glium/glium) (OpenGL, `glutin` e `winit`)
- [nalgebra](https://nalgebra.org/) (álgebra linear e transformações 3D)

## Como Executar

### Pré-requisitos

- Toolchain do Rust instalada (`rustc` e `cargo`)
- Drivers gráficos com suporte a OpenGL

### Rodando o projeto

```bash
git clone https://github.com/miguelmarimba22/3d-simulador-minimo.git
cd 3d-simulador-minimo
cargo run
```

Para melhor desempenho:

```bash
cargo run --release
```

## Controles

- **Botão esquerdo do mouse:** trava e oculta o cursor na janela.
- **Mover o mouse:** rotaciona a câmera (com o cursor travado).
- **Tecla ESC** libera o faz mostrar o cursor novamente.
- **Fechar janela:** encerra a aplicação.