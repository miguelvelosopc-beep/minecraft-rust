# Voxel Rust Mobile — protótipo 0.2

Jogo voxel independente escrito em Rust, inspirado no gênero sandbox de blocos. Não utiliza código nem assets proprietários do Minecraft.

## Recursos implementados

- Renderização 3D com Macroquad.
- Terreno procedural limitado, com colinas, camadas de solo e árvores simples.
- Câmera em primeira pessoa, mira central e seleção do bloco apontado.
- Movimento, colisão básica, gravidade e pulo.
- Controles touchscreen: direcional, pulo, minerar, colocar e trocar bloco.
- Hotbar com sete tipos de bloco selecionáveis por toque.
- Salvamento manual do mundo em `world.json`.
- Teclado: WASD, espaço, E para minerar, F para colocar, Q para trocar bloco e F5 para salvar.

## Executar no computador

Com Rust e Cargo instalados:

```bash
cargo run --release
```

## Android

Ainda não existe APK compilado e validado. A compilação Android exige Android SDK/NDK e o target Rust correspondente (normalmente `aarch64-linux-android`). Consulte a documentação do [Macroquad](https://macroquad.rs/) e seu [repositório](https://github.com/not-fl3/macroquad).

## Limitações conhecidas

- O mundo inicial é limitado; ainda não há chunks infinitos.
- Colisão simplificada.
- Salvamento básico, sem restauração refinada da posição do jogador.
- Ainda não há inventário com quantidades, crafting, mobs, áudio, multiplayer, iluminação dinâmica ou ciclo dia/noite.
- Raycast por amostragem, sujeito a refinamento.
- Controles precisam de testes em aparelhos reais.

## Licença

MIT para o código original deste repositório.