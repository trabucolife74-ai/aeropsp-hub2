# AeroPSP Hub

## Árvore
```
aeropsp-hub/
├─ .github/workflows/build.yml
├─ index.html  package.json  tsconfig.json  catalog.json
├─ src/        main, core, library, shop, panels (cheats/FPS), settings, themes.css
└─ src-tauri/  Cargo.toml, tauri.conf.json, capabilities/
   └─ src/     lib, library, download, cheats, emulator
```

## Build
- Requisitos: Node 22, Rust estável, WebView2 e MSVC Build Tools (Android: SDK, NDK, JDK 17).
- `npm install`, depois `npx tauri icon seu-icone.png`, depois `npm run tauri dev` ou `npm run tauri build`.
- Release: `git tag v0.1.0 && git push --tags`.
- Instale o PPSSPP separadamente e aponte o executável e a pasta memstick em Desempenho.
- Loja: hospede o `catalog.json` em https com URLs e SHA-256 reais, só de conteúdo que você pode distribuir.

## Atualizador
Rode `npx tauri signer generate`, coloque a chave pública e seu repositório em `tauri.conf.json`,
ative `bundle.createUpdaterArtifacts`, defina o segredo `TAURI_SIGNING_PRIVATE_KEY` no workflow
e publique `latest.json` e as assinaturas na Release. O workflow atual não faz essa parte.

## Limitações reais
- **60 FPS:** muitos jogos têm o limite no próprio código. O perfil só ajusta gráficos; é preciso um
  cheat/patch específico do ID e da região, que pode acelerar o jogo ou quebrar a física.
- **Frameskip** não aumenta a fluidez real. **Skip buffer effects** pode causar tela preta ou falhas.
- **Android:** a biblioteca lista a pasta escolhida e abre o jogo no PPSSPP (sem capa nem Game ID). Cheats e perfis
  não são gravados, e jogos baixados pela loja ficam em área privada, sem acesso pelo PPSSPP. APK de debug, arm64.
- **CHD:** importado sem Game ID, título ou capa.
- **Libretro:** não integrado; o núcleo usado é o PPSSPP standalone.
- Updates incrementais de capas e pacotes de cheats ainda não existem; só o catálogo, com cache.
- As chaves do `ppsspp.ini` podem mudar entre versões do PPSSPP; um backup é criado a cada aplicação.
