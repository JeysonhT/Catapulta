# Catapulta

Launcher de aplicaciones para Windows hecho con Tauri, Svelte y TypeScript.

## Recommended IDE Setup

[VS Code](https://code.visualstudio.com/) + [Svelte](https://marketplace.visualstudio.com/items?itemName=svelte.svelte-vscode) + [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode) + [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer).

## Aplicaciones

El launcher escanea el Menu Inicio al abrirse:

- Carpeta del usuario: `%APPDATA%\Microsoft\Windows\Start Menu\Programs`
- Carpeta global: `%ProgramData%\Microsoft\Windows\Start Menu\Programs`

Toma los accesos directos (`.lnk`) y programas (`.exe`). Tambien agrega las apps de Microsoft Store (por ejemplo, WhatsApp): Windows no les crea un acceso directo en esas carpetas, sino que las lista en la carpeta virtual del shell `shell:AppsFolder` con un identificador (AppUserModelID).
Omite la carpeta `Startup`, los desinstaladores y las herramientas de administracion de Windows (carpetas `Administrative Tools`, `Windows Tools`, `System Tools` y accesos como el Desfragmentador, el Visor de eventos o el Editor del registro).
Si quieres una de esas herramientas, agregala a mano desde configuraciones.
Los programas propios agregados en configuraciones aparecen primero.

En la lista del lanzador, el boton de ojo oculta un acceso. Los accesos ocultos aparecen en configuraciones y se pueden volver a mostrar.
La ventana del lanzador mide 600x300. La pantalla de configuraciones se abre mas alta (600x560).

## Integracion con Windows

- Instancia unica: si abres la app otra vez, se muestra la ventana que ya esta abierta.
- Bandeja del sistema: el icono junto al reloj abre la app con clic izquierdo y tiene un menu con `Abrir` y `Salir`.
- Inicio automatico: el interruptor `Iniciar con Windows` en configuraciones registra o quita la app del arranque de Windows.

## Atajo global del launcher

El atajo por defecto es `Ctrl+Alt+Space`. Muestra u oculta el launcher desde cualquier app.
Puedes cambiarlo en la pantalla de configuraciones: haz clic en el atajo y presiona la nueva combinacion.

## Advertencia de uso: atajos reservados por Windows

Windows ya usa estos atajos. No los uses como atajo global del launcher.
Si usas uno de ellos, Windows puede rechazar el registro o el atajo no funciona.

| Atajo | Accion |
|---|---|
| `Ctrl+Alt+Del` | Pantalla de seguridad. Windows lo reserva. No se puede usar. |
| `Ctrl+Shift+Esc` | Abre el Administrador de tareas. |
| `Ctrl+Alt+Tab` | Muestra los programas abiertos. |
| `Ctrl+Esc` | Abre el menu Inicio. |
| `Ctrl+Shift` | Cambia el idioma del teclado. |
| `Alt+Tab` | Cambia de programa. |
| `Alt+Shift+Tab` | Cambia de programa hacia atras. |
| `Alt+F4` | Cierra la ventana activa. |
| `Alt+Space` | Abre el menu de la ventana activa. |
| `Alt+Esc` | Pasa a la siguiente ventana. |
| `Alt+Shift` | Cambia el idioma del teclado. |
| `Alt+Enter` | Abre propiedades en el Explorador. |

Warnings adicionales:

- Windows tambien reserva casi todos los atajos con `Win`, como `Win+L`, `Win+D`, `Win+E`, `Win+R`, `Win+Tab` y `Win+Space`.
- Algunas apps usan `Ctrl+Alt+Space` como atajo interno (por ejemplo, Visual Studio). El atajo global tiene prioridad, pero puede tapar esa funcion dentro de la app enfocada.
- Si otra app ya registro el mismo atajo global, Windows lo rechaza. La pantalla de configuraciones muestra el error.
- Requiere al menos una tecla modificadora (`Ctrl`, `Alt`, `Shift`) con una letra o numero, o una tecla de funcion (`F1` a `F12`).
