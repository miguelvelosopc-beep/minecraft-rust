# Voxel Rust Mobile

Protótipo de jogo voxel independente escrito em Rust com Macroquad. É inspirado no gênero sandbox de blocos e não utiliza código ou assets proprietários do Minecraft.

[![Rust CI and builds](https://github.com/miguelvelosopc-beep/minecraft-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/miguelvelosopc-beep/minecraft-rust/actions)

## O que já existe

- Mundo procedural limitado com colinas, camadas de grama, terra, pedra e areia.
- Árvores simples.
- Câmera em primeira pessoa, movimentação, gravidade, pulo e colisão básica.
- Mineração e colocação de blocos.
- Sete tipos de blocos e hotbar.
- Controles touchscreen com direcional, botão de pulo, mineração, colocação e rotação de câmera.
- Teclado: WASD, espaço, E para minerar, F para colocar, Q para trocar bloco e F5 para salvar.
- Salvamento manual em `world.json`.
- Testes automatizados para terreno, busca de blocos e raycast.

## Rodar localmente

Instale Rust estável pelo site oficial https://www.rust-lang.org/tools/install e execute:

```bash
cargo run
```

Para uma compilação otimizada:

```bash
cargo build --release
```

## GitHub Actions: compilar sem instalar Rust no PC

O workflow em `.github/workflows/ci.yml` faz:

1. Formatação do código Rust.
2. Verificação de compilação.
3. Execução dos testes.
4. Build otimizado para Linux e Windows.
5. Build de APK Android ARM64 usando a ferramenta Docker do Macroquad.

Para iniciar manualmente: abra a aba **Actions**, selecione **Rust CI and builds** e clique em **Run workflow**. Ao terminar, abra a execução e baixe os arquivos na seção **Artifacts**. O APK Android aparece como `voxel-rust-android-arm64`; o executável Windows como `voxel-rust-Windows`.

## Estado e limitações

Este ainda é um protótipo. Não há chunks infinitos, inventário com quantidades, crafting, criaturas, áudio, multiplayer, iluminação dinâmica ou ciclo dia/noite. A colisão e o raycast são simplificados. O APK e os executáveis só devem ser considerados prontos depois de uma execução bem-sucedida do workflow e testes em dispositivos reais.

## Licença

MIT para o código original deste repositório.
