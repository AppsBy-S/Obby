# Pruebas manuales

Lista para comprobar Obby en Windows antes de publicar una versión.

## Automáticas

- `cargo test` en `src-tauri/` (en Windows): pruebas de la decisión éxito/error de Claude Code.
- `cargo clippy --target x86_64-pc-windows-msvc` sin avisos.

## Manuales

| # | Prueba |
|---|---|
| 1 | Con otra ventana en primer plano, Obby aparece sin quitarle el foco. No sale en la barra de tareas ni en Alt-Tab. Fondo transparente, también al arrancar. Sigue encima de ventanas maximizadas. |
| 2 | Primer arranque en la esquina inferior derecha. Las 8 posiciones del panel funcionan, por encima de la barra de tareas y con un pequeño margen, también con la barra en otro lado. |
| 3 | Arrastrar y soltar: se ajusta al anclaje más cercano; el panel lo refleja y se mantiene al reiniciar. |
| 4 | Con 2 monitores y distintos DPI: se ancla en el monitor donde se suelta. Con escala 125 % y 150 % los píxeles siguen nítidos. |
| 5 | Clic: aparece el renglón hacia el lado con espacio. Enter envía; Escape, clic fuera u otro clic en Obby lo cierran. |
| 6 | Orden correcta: «Hecho». Orden fallida, carpeta inexistente, CLI ausente, tiempo máximo superado o permiso no concedido: «Error, no se ha podido completar». Mientras trabaja anima «pensando»; tres órdenes seguidas se ejecutan de una en una. |
| 7 | Sin ningún sonido (no aparece en el mezclador de volumen). |
| 8 | Tamaño x1–x8, color y skin cambian en caliente y sin suavizado. «Añadir skin…» instala una skin válida y rechaza una incompleta. |
| 9 | Cuentas: «Iniciar sesión» abre el navegador y la tarjeta pasa a «Sesión iniciada». Cambiar de cuenta sin cerrar Obby: cada orden usa la cuenta marcada y su skin. |
| 10 | «Carpetas que puede usar Claude»: añadir y quitar actualiza el `settings.json` de Claude Code sin perder otros ajustes. Una orden con un nombre aproximado de carpeta («la carpeta de ideas») encuentra la carpeta correcta. |
| 11 | Codex CLI como proveedor ejecuta una orden simple. |
| 12 | Un perfil sin sesión iniciada da «Error» aunque el texto de la respuesta parezca normal. |
| 13 | Sin tráfico de red propio (solo el de la CLI), sin accesos al portapapeles, sin hooks globales, sin archivos de historial ni de log. |
| 14 | Bandeja: clic izquierdo abre el panel; «Mostrar u ocultar muñeco» y «Salir» funcionan; cerrar el panel no cierra Obby. |
| 15 | Instalador sin permisos de administrador; aparece en el menú Inicio y en *Configuración > Aplicaciones > Inicio* (desactivado). El interruptor del panel y el de Windows coinciden. Al desinstalar no quedan valores `Obby` en el registro de inicio. |
| 16 | En reposo CPU ≈ 0 %; oculto, igual; en ahorro de batería la animación se para en ≤ 30 s. |
| 17 | Abrir el acceso directo dos veces: solo hay un Obby. |

## CLI simulada

Para probar sin gastar uso de la IA, crea una carpeta con este `claude.cmd`, ponla la primera en el `PATH` de una terminal y arranca Obby desde ella:

```bat
@echo off
more >nul
echo {"type":"result","subtype":"success","is_error":false,"result":"ok","permission_denials":[]}
```

Cambia la línea `echo` para simular `"is_error":true`, un permiso denegado (`"permission_denials":[{"tool_name":"Write"}]`) o un tiempo máximo superado (`timeout /t 60 >nul`).
