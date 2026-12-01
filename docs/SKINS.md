# Cómo crear skins para Obby

Una **skin** es el aspecto del muñeco: una carpeta con un `skin.json` y cuatro hojas de sprites PNG. Obby trae una sola skin original (`skins/default/`); las demás las crea cada usuario.

> **Aviso de derechos de autor.** Comparte solo sprites que hayas hecho tú o cuya licencia permita redistribuirlos. No subas al repositorio ni compartas en los issues skins con personajes de videojuegos, series u otras obras con copyright. Puedes usarlas en tu propio equipo, pero no publicarlas.

## Estructura de la carpeta

```
mi-skin/
├─ skin.json
├─ idle.png
├─ thinking.png
├─ success.png
└─ error.png
```

El nombre de la carpeta es el nombre de la skin y solo puede tener letras, números, `_` y `-`. `default` está reservado.

## `skin.json`

```json
{
  "name": "mi-skin",
  "version": 1,
  "provider": "claude",
  "frame_size": 32,
  "animations": {
    "idle":     { "sheet": "idle.png",     "frames": 4, "fps": 2 },
    "thinking": { "sheet": "thinking.png", "frames": 4, "fps": 4 },
    "success":  { "sheet": "success.png",  "frames": 4, "fps": 6 },
    "error":    { "sheet": "error.png",    "frames": 4, "fps": 6 }
  }
}
```

| Campo | Significado |
|---|---|
| `name` | Nombre de la skin (informativo; manda el nombre de la carpeta). |
| `version` | Versión del formato. Ahora `1`. |
| `provider` | Informativo: proveedor de IA para el que se pensó. |
| `frame_size` | Lado del fotograma cuadrado en píxeles (1–256). Obby lo multiplica por el «Tamaño» del panel. |
| `animations` | Las cuatro son **obligatorias**: `idle` (reposo), `thinking` (pensando), `success` (orden completada) y `error` (orden fallida). |
| `sheet` | Archivo PNG de esa animación, dentro de la misma carpeta. |
| `frames` | Número de fotogramas de la hoja (1–64). |
| `fps` | Fotogramas por segundo (más de 0 y como máximo 30). Usa valores bajos en `idle` para gastar menos CPU. |

`success` y `error` se reproducen unos 3,5 s y luego vuelve la animación de reposo o de pensando.

## Hojas de sprites PNG

- Una **tira horizontal** por animación: ancho = `frames × frame_size`, alto = `frame_size`.
- PNG con **transparencia** (el fondo de Obby es transparente).
- Pixel art a tamaño real (por ejemplo 32×32 por fotograma). Obby lo amplía sin suavizado.
- Cada archivo, como máximo 4 MB.
- Deja algo de margen arriba si la animación de éxito hace saltar al personaje.

Ejemplo con `frame_size` 32 y 4 fotogramas: una imagen de 128×32.

## Instalar una skin

1. Abre el panel de control (icono de Obby en la bandeja).
2. En la pestaña **Skins**, pulsa **«Añadir skin…»** y elige la carpeta de la skin. En esa misma pestaña ves todas las skins animadas, eliges la general con un clic y borras las que no quieras con ✕.
3. Elígela como **skin general** o en el desplegable **«Sprite»** de una cuenta. Así cada cuenta de Claude puede tener su propio muñeco y ves de un vistazo con cuál estás trabajando.

Obby copia la skin a `%APPDATA%\com.obby.desktop\skins\<nombre>\`. También puedes copiarla ahí a mano. Si una skin no es válida, Obby usa la skin por defecto.

El deslizador **Color** del panel tiñe cualquier skin; «Restablecer» la deja con sus colores originales.

## Herramientas (`tools/`)

Necesitan Python 3 y Pillow (`pip install pillow`).

### `make_sprites.py`

Genera la skin por defecto (`skins/default/`) y los iconos de la app (`src-tauri/icons/`) dibujando el personaje por código. Úsalo como ejemplo de cómo construir las cuatro animaciones píxel a píxel; la paleta está en constantes al principio del archivo.

```
python tools/make_sprites.py
```

### `skin_desde_imagen.py`

Crea una skin completa a partir de **una sola imagen PNG** con fondo transparente:

```
python tools/skin_desde_imagen.py mi-personaje.png mi-skin ruta\a\mi-skin
```

- Si la imagen está ampliada (x2, x3, x4), la reduce a su tamaño real.
- Recorta el personaje y lo coloca abajo y centrado en un fotograma cuadrado.
- Genera las animaciones: reposo (respira), pensando (respira y aparecen 1, 2 y 3 puntos), éxito (salta) y error (tiembla).

Después instálala con «+ Añadir skin…». Si el personaje se ve muy grande, baja el «Tamaño» en el panel.

## Compartir una skin

Abre un issue con la plantilla **«Compartir una skin»** y adjunta la carpeta en un `.zip`. Indica que el arte es tuyo o su licencia.
