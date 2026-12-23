# Punchy for Starling

Mod original de animações em primeira pessoa para **Starling 0.9.3 / Minecraft 26.3**, inspirado no estilo do Punchy.

Nesta primeira entrega, o foco é apenas:

- mãos visíveis em primeira pessoa;
- movimento fluido ao andar e correr;
- golpes com mais peso.

Mineração, comer e itens balançando ficam para as próximas iterações.

## Versões confirmadas

- Starling: `0.9.3` (tag `v0.9.3`, commit `e8f7d1528fd3384287110e52b62f770e0bae0df6`)
- Minecraft: `26.3`
- Sunrise SDK pin: `814d486a73389a36d02a4e5b1e04e43edd13a439`

O SDK público mais recente disponível é anterior ao commit do Starling 0.9.3. O pacote é compilado contra esse SDK e deve ser testado no Starling 0.9.3; compatibilidade final só é confirmada em jogo.

## Compilação

O workflow `.github/workflows/build.yml` instala o `cargo-sunrise-mod` do SDK pinado, executa:

```sh
cargo sunrise-mod check
cargo sunrise-mod build
```

e publica o `.smod` como artefato do GitHub Actions.

## Instalação para teste

1. Baixe o artefato `punchy-for-starling-smod` do GitHub Actions.
2. Abra o `.smod` com o Starling 0.9.3.
3. Ative o mod em **Options > Mods**.
4. Toque em **Options > Mods > Compile**.
5. Reinicie o jogo quando solicitado.
6. Teste andar, correr e atacar em primeira pessoa.

## Observação sobre o mod original

O arquivo original é um mod Fabric para Java Edition, não para Starling. Este projeto usa apenas a referência visual; não copia código, scripts ou assets do mod original.
