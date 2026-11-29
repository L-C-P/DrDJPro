# Escenas MIDI y acompañamiento

## Crear y volver a abrir una escena
Con el editor de escenas puedes fijar una melodía como notas MIDI y probar un acompañamiento de bajo o acordes adecuado. Abre Set → Planificar set… → Editor de escena MIDI, comienza con New y dale un nombre a la escena. Establece el BPM, el compás, el número de compases (Bars) y la tonalidad (Key). Confirma con Confirm timing / key.
Selecciona Save y una carpeta. La escena se guarda con su nombre y la extensión .drdjscene.json. Para continuar trabajando, introduce el mismo nombre de escena, selecciona Open y luego la carpeta. Undo deshace el último paso de edición.

## Editar notas y vincular con pads de sampler
En la pestaña Events, selecciona el rol Melody, Accompaniment o uno de los cuatro Pads. Con Pitch y Velocity estableces la altura del tono y la fuerza del ataque. Iniciar tick y Duration determinan el inicio y la duración en ticks MIDI. Approved confirma la nota. Add la crea. Para realizar cambios en una nota existente, marca la fila y haz clic en Update tras la edición. Remove elimina la nota seleccionada.
En la pestaña Groove del sampler, selecciona las pistas de Pad que deben recibir el mismo groove. Con Intensity (%) ajustas la intensidad y con Max shift (ms) el desplazamiento temporal máximo. Aplicar groove aplica ambos ajustes. A través de Escuchar groove del sampler escuchas el resultado en la salida de auriculares separada.

## Transferir una frase de audio a notas de melodía
1. Primero, confirma el tempo de la escena. En la biblioteca, marca una grabación con una melodía monofónica claramente reconocible y abre la pestaña Frase de audio. Selecciona Original / isolated file o un Stem de bajo o voz preparado.
2. Limita la transición con Source start (s) y Duration (s) a un máximo de 60 segundos. Enlazar audio seleccionado vincula el fragmento con la escena. Escuchar original lo reproduce en los auriculares.
3. Transcribir pista seleccionada obtiene sugerencias de notas y reemplaza con ellas los eventos de melodía anteriores de la escena. Verifica las alturas de tono y los ataques en la pestaña Events. Marca Approved para las notas adecuadas y cópialas con Update.
4. Compara las notas confirmadas con Escuchar notas frente a la transición original. Export melody MIDI escribe la melodía en la carpeta de salida seleccionada.

## Generar un acompañamiento de bajo o acordes
Utiliza una escena de cuatro compases con tonalidad mayor o menor confirmada, tempo confirmado y notas de melodía confirmadas. Haz clic en Generar variantes de bajo y acordes en la pestaña Accompaniment. Con Solo original, Escuchar graves y Escuchar acordes comparas las variantes con la transición vinculada en los auriculares. Detener vista previa detiene la previsualización. Usar bajo o Usar acordes aplica el acompañamiento deseado. Export accompaniment MIDI lo escribe como archivo MIDI.

## Transferir notas a otra escala
Selecciona en la pestaña Scale la tónica y mayor o menor para la escala de origen y la de destino. Haz clic en Mapear notas. Verifica los cambios propuestos. Para una nota cromática o una nota fuera del rango MIDI, Mantener pitch original mantiene la altura de tono anterior. Para tomar tu propia decisión, introduce la altura de tono MIDI deseada y confirma con Use MIDI pitch.
Compara la versión de origen y la de destino con Escuchar fuente y Escuchar destino. Aplicar mapeo aplica la asignación verificada en la escena. Con Discard descartas la sugerencia.
