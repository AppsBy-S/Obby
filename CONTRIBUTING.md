# Cómo contribuir

¡Gracias por querer mejorar Obby!

## Antes de empezar

- Para errores o ideas, abre primero un issue y explica el caso.
- Obby es deliberadamente pequeño: un muñeco, un renglón y dos respuestas. Las propuestas que añadan funciones grandes conviene hablarlas antes en un issue.
- Respeta la privacidad: nada de telemetría, capturas de pantalla, lectura del portapapeles, hooks globales ni opciones que salten los permisos de la IA.

## Entorno

Sigue la sección «Compilar desde el código» del [README](README.md). Para probar en caliente:

```
npm install
npm run dev
```

## Cambios

1. Crea una rama desde `main`.
2. Comprueba en Windows que compila (`npm run build`) y repasa las pruebas de [docs/PRUEBAS.md](docs/PRUEBAS.md) que afecten a tu cambio.
3. En Rust, pasa `cargo fmt` y `cargo clippy` en `src-tauri/`.
4. Textos de la interfaz en español.
5. Añade una línea en [CHANGELOG.md](CHANGELOG.md), en «Sin publicar».
6. Abre el pull request explicando qué cambia y cómo lo has probado.

## Skins

Las skins no se incluyen en el repositorio, salvo la original `skins/default/`. Para compartir una, usa la plantilla de issue «Compartir una skin» y lee el aviso de derechos de autor de [docs/SKINS.md](docs/SKINS.md).

## Licencia

Al contribuir aceptas que tu código se publique con la [licencia MIT](LICENSE) del proyecto.
