# Proveedores de IA y sugerencias

Desde Configuración → Configuración de análisis… puedes solicitar una sugerencia para un tema seleccionado. Eliges qué función de las tres activas, qué modelo responde y si debe recibir título e intérprete.

## Seleccionar y conectar proveedor

Abre Proveedores. Selecciona el acceso que deseas utilizar.

- Servidor de modelos local. Inicia el servidor en tu ordenador y haz clic en Detectar IA local. Selecciona un resultado, verifica la URL base y el modelo, y haz clic en Guardar. Si tu servidor se ejecuta en un puerto diferente, introduce la dirección manualmente en Nuevo proveedor.
- Clave API. Haz clic en Nuevo proveedor, selecciona la plantilla e introduce el modelo y la clave. Para un servicio externo, desactiva Solo IA local y confirma la dirección externa si el formulario lo solicita. Guardar y probar envía una pequeña solicitud. Esto puede generar costos en el proveedor.
- Suscripción a ChatGPT. En Nuevo proveedor, selecciona la plantilla de OpenAI y Suscripción a ChatGPT. Guarda el proveedor e inicia Continuar con ChatGPT. Completa la autorización en el navegador del sistema. Obtener modelos muestra los modelos disponibles para este acceso. Cuáles son utilizables depende de tu cuenta.

## Comprender las funciones

- El asistente te ofrece una breve sugerencia de texto y puede consultar el título y el artista mediante una herramienta de lectura. Para ello, selecciona un modelo con chat y herramientas.
- Las explicaciones proporcionan una sugerencia de texto basada en los mismos metadatos. Para esto, basta con un modelo con chat. Tú decides qué sugerencias probar en tu set.
- Los embeddings convierten el título y el artista en un vector numérico. Con un modelo configurado para embeddings, puedes probar cuántas dimensiones proporciona. La aplicación te muestra esta cantidad.

## Sugerencias para el título seleccionado

1. Selecciona una pista en la biblioteca.
2. Abre Configuración → Configuración de análisis… y selecciona entre las funciones Asistente, Embeddings o Explicaciones.
3. Selecciona el proveedor y el modelo. Con un proveedor en la nube, la aplicación muestra la clase de datos y solicita tu autorización para esta asignación.
4. Haz clic en Asignar y luego en Ejecutar para el título seleccionado. Recibirás una sugerencia para la pista elegida o la dimensión del vector generado. Los modelos con capacidad de streaming pueden mostrar texto mientras se genera la respuesta.

Al cancelar, terminas una solicitud en curso. El asistente de biblioteca local, el análisis de audio y la reproducción funcionan también sin proveedor.

## Gestionar credenciales y solucionar errores

- Solo la IA local limita las solicitudes al propio equipo. Un servidor en la red Wi-Fi se considera externo. La búsqueda automática comprueba exclusivamente tres puertos locales estándar.
- Revocar el acceso termina el acceso en la nube para la asignación. Con Asignar resolver, desactivas la función.
- El contador de sesiones muestra las solicitudes y los tokens informados por el proveedor. El límite de tokens opcional sirve como indicación. Los límites tarifarios vinculantes y los costes los ves en el proveedor.
- Una clave introducida se puede reemplazar o eliminar. Al duplicar un proveedor, introduces su acceso por separado. Si eliminas el proveedor, la app también elimina sus credenciales y asignaciones.
- Windows utiliza la administración de credenciales, macOS el llavero y Linux el Servicio de secretos para la llave de la caja fuerte. Si el servicio está bloqueado o falta, la página de IA muestra el modo de sesión. Para el almacenamiento permanente, desbloqueas el servicio, reinicias Dr. DJ Pro y guardas la clave.
- Desvincular cuenta termina la sesión local de ChatGPT e intenta revocar el acceso en OpenAI. Si la app informa una revocación pendiente, puedes eliminar el acceso en tu cuenta. Eliminar todas las credenciales de IA borra las claves locales y los datos de cuenta para todos los proveedores.
- Proveedor local no disponible. Comprueba el servidor, el puerto y el modelo cargado. A continuación, marca el proveedor guardado y haz clic en Probar conexión.
- Autenticación fallida. Reemplaza la clave o vuelve a iniciar sesión en la cuenta.
- Modelo no encontrado. Consulta los modelos del proveedor y guarda el identificador correspondiente.
- Sin compartición en la nube. Comprueba el interruptor global y la compartición de la función individual.
- El proveedor indica un límite. Comprueba tu uso con el proveedor seleccionado. Solo se utilizará otro proveedor si lo seleccionas tú mismo.
