# Changelog

Todos los cambios relevantes de Obby. Formato basado en [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/); versiones según [SemVer](https://semver.org/lang/es/).

## [Sin publicar]

### Añadido

- Pestaña «Skins» en el panel: tarjetas con vista previa animada, qué cuentas usa cada skin, clic para usarla como general, borrar skins y añadir nuevas.

## [0.1.0] - 2026-12-01

Primera versión.

### Añadido

- Muñeco en pixel art siempre encima, transparente y sin robar el foco, con 8 posiciones de anclaje, arrastre con ajuste al anclaje más cercano y soporte de varios monitores y DPI.
- Renglón para escribir órdenes y bocadillo con «Hecho» o «Error, no se ha podido completar».
- Ejecución en segundo plano con Claude Code (`claude -p`) o Codex CLI (`codex exec`), en cola de una en una y con tiempo máximo.
- Varias cuentas de Claude con inicio de sesión desde el panel, estado de sesión y skin propia por cuenta.
- «Carpetas que puede usar Claude»: acceso a carpetas elegidas desde el panel y búsqueda de carpetas por nombre aproximado.
- Panel de control: proveedor, cuentas, carpeta de trabajo, tiempo máximo, posición, tamaño, color, skins e «Iniciar con Windows» (sincronizado con Configuración > Aplicaciones > Inicio).
- Sistema de skins con instalación desde el panel y herramientas para crearlas.
- Instalador NSIS para el usuario actual, sin permisos de administrador.
