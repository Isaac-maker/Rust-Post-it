 <div align="center">

<img src="assets/banner.png" alt="Rust-Post-it - Tus notas, siempre a la vista" width="100%">

# Rust-Post-it

**Tus notas, siempre a la vista.**

Aplicación de notas adhesivas nativa para Windows 11, desarrollada con Rust.

[![Windows 11](https://img.shields.io/badge/Windows-11-0078D4?logo=windows11&logoColor=white)](https://www.microsoft.com/windows/)
[![Rust](https://img.shields.io/badge/Made%20with-Rust-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Platform](https://img.shields.io/badge/Platform-Windows-blue)](https://github.com/Isaac-maker/Rust-Post-it)
[![GitHub](https://img.shields.io/badge/Open%20Source-GitHub-181717?logo=github)](https://github.com/Isaac-maker/Rust-Post-it)

</div>

---

## 📌 ¿Qué es Rust-Post-it?

**Rust-Post-it** es una aplicación ligera de notas adhesivas para Windows 11, desarrollada en Rust utilizando APIs nativas de Windows.

Permite crear notas directamente en el escritorio, organizarlas libremente y mantener información importante siempre visible.

Su objetivo es ofrecer una experiencia sencilla, rápida y funcional, sin depender de servicios externos ni cuentas de usuario.

## ✨ Características

- 📝 **Notas independientes:** crea tantas notas como necesites.
- 🖱️ **Mover y redimensionar:** coloca y ajusta tus notas libremente en el escritorio.
- 📌 **Siempre visible:** mantén tus notas por encima de otras ventanas.
- 🎨 **Personalización:** cambia colores, fuentes, tamaños y estilos del texto.
- 🌈 **Seis colores predefinidos:** amarillo, rosa, naranja, verde, azul y morado.
- 🖌️ **Colores personalizados:** selecciona el color que prefieras.
- 💾 **Guardado automático:** tus notas se almacenan localmente.
- 🔄 **Restauración automática:** recupera tus notas al iniciar la aplicación.
- 🖥️ **Bandeja del sistema:** administra las notas y controla la aplicación desde el área de notificaciones.
- ⚡ **Ligera y nativa:** desarrollada con Rust y tecnologías propias de Windows.

## 🎨 Colores disponibles

| Color | Código hexadecimal |
|---|---|
| 🟡 Amarillo | `#F8DE3A` |
| 🌸 Rosa | `#F26A99` |
| 🟠 Naranja | `#FF8138` |
| 🟢 Verde | `#5ED07B` |
| 🔵 Azul | `#55C0DF` |
| 🟣 Morado | `#B85FDE` |

También puedes seleccionar colores personalizados desde la aplicación.

## ⌨️ Atajos de teclado

| Atajo | Función |
|---|---|
| `Ctrl + N` | Crear una nota nueva |
| `Ctrl + T` | Abrir las opciones de formato de texto |
| `Ctrl + Rueda del ratón` | Ajustar el tamaño del texto |
| `Ctrl + A` | Seleccionar todo el texto de la nota |

## 📥 Instalación

La forma más sencilla de utilizar Rust-Post-it es descargar el instalador para Windows.

<div align="center">

### Rust-Post-it v1.1.0

[![Descargar](https://img.shields.io/badge/⬇%20DESCARGAR-Rust--Post--it%20v1.1.0-2563EB?style=for-the-badge)](https://github.com/Isaac-maker/Rust-Post-it/releases/download/v1.1.0/PostIt-Setup.exe)

**[Descargar PostIt-Setup.exe](https://github.com/Isaac-maker/Rust-Post-it/releases/download/v1.1.0/PostIt-Setup.exe)**

</div>

1. Descarga el instalador.
2. Ejecuta `PostIt-Setup.exe`.
3. Sigue las instrucciones de instalación.
4. Abre Rust-Post-it desde el menú Inicio.

> **Nota:** El instalador no está firmado digitalmente, por lo que Windows podría mostrar una advertencia de seguridad.

## 🛠️ Compilar desde el código fuente

Si deseas compilar el proyecto por tu cuenta, puedes obtener el código fuente desde GitHub.

### Requisitos

- Windows 11.
- [Rust](https://www.rust-lang.org/tools/install).
- Cargo (incluido con Rust).
- [NSIS](https://nsis.sourceforge.io/Download), si deseas generar el instalador.

### Clonar el repositorio

```bash
git clone https://github.com/Isaac-maker/Rust-Post-it.git
```

Entra en el directorio:

```bash
cd Rust-Post-it
```

### Compilar

Ejecuta:

```bash
cargo build --release
```

El ejecutable se encontrará en:

```text
target/release/postit.exe
```

### Crear el instalador

Con NSIS instalado y disponible en el PATH:

```bash
makensis /INPUTCHARSET UTF8 installer/postit.nsi
```

## 💾 Almacenamiento

Rust-Post-it guarda las notas localmente en el siguiente directorio:

```text
%APPDATA%\PostIt\notas.txt
```

La aplicación utiliza este archivo para conservar y restaurar las notas automáticamente.

- No necesitas crear una cuenta.
- No necesitas iniciar sesión.
- Tus notas se almacenan en tu equipo.

## 🧰 Tecnologías utilizadas

| Tecnología | Uso |
|---|---|
| **Rust** | Lenguaje principal |
| **Windows API** | Integración nativa con Windows |
| **Win32 / GDI** | Interfaz gráfica y dibujo |
| **windows-sys** | Acceso a las APIs de Windows |
| **Cargo** | Gestión de dependencias y compilación |
| **NSIS** | Creación del instalador |

## 🤝 Contribuciones

¡Las contribuciones son bienvenidas!

Si deseas mejorar Rust-Post-it, corregir errores o proponer nuevas funcionalidades:

1. Haz un fork del repositorio.
2. Crea una rama para tus modificaciones.
3. Implementa y prueba tus cambios.
4. Envía un Pull Request con una descripción de tus aportes.

También puedes utilizar la sección [Issues](https://github.com/Isaac-maker/Rust-Post-it/issues) para reportar errores o sugerir mejoras.

## 👨‍💻 Autor

Desarrollado por **[Isaac-maker](https://github.com/Isaac-maker)**.

Proyecto open source creado con Rust para Windows 11.

---

<div align="center">

**Rust-Post-it**

*Organiza tus ideas. Mantén todo a la vista.*

⭐ Si te gusta el proyecto, considera darle una estrella en GitHub.

[GitHub Repository](https://github.com/Isaac-maker/Rust-Post-it)

</div>
