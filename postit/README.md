# Post-it para Windows 11

Notas adhesivas ligeras, hechas en Rust con la API nativa de Windows.

Creado por [Isaac-maker](https://github.com/Isaac-maker).

## Instalar
Descarga **PostIt-Setup.exe** desde la sección [Releases](../../releases/latest) y ejecútalo.
No requiere permisos de administrador.

> El instalador no está firmado: si Windows muestra un aviso, pulsa "Más información" y "Ejecutar de todas formas".

## Funciones
- Mueve y redimensiona las notas; fíjalas encima de cualquier ventana.
- Cualquier tipografía instalada, estilo y tamaño (`Ctrl+T`, `Ctrl` + rueda).
- 6 colores o el que quieras.
- Guardado automático en `%APPDATA%\PostIt\notas.txt`.
- `Ctrl+N` crea una nota; el icono junto al reloj permite mostrarlas todas o salir.

## Compilar
Instala [Rust](https://rustup.rs) y [NSIS](https://nsis.sourceforge.io), luego:

```
cargo build --release
makensis /INPUTCHARSET UTF8 installer\postit.nsi
```
