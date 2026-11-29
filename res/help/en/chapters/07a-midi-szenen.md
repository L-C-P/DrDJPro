# MIDI Scenes and Accompaniment

## Creating and Reopening a Scene
With the scene editor, you can record a melody as MIDI notes and try out a suitable bass or chord accompaniment. Open Set → Plan Set… → MIDI scene editor, start with New, and give the scene a name. Set BPM, time signature, number of bars, and key. Confirm with Confirm timing / key.
Select Save and a folder. The scene is saved under its name with the extension .drdjscene.json. To continue working, enter the same scene name, select Open, and then choose the folder. Undo reverses the last editing step.

## Editing Notes and Coupling Sampler Pads
In the Events tab, select the role Melody, Accompaniment, or one of the four Pads. Use Pitch and Velocity to set the pitch and strike strength. Start tick and Duration determine the onset and length in MIDI ticks. Approved confirms the note. Add creates it. To modify an existing note, select the row and click Update after editing. Remove deletes the selected note.
In the Sampler groove tab, select the pad tracks that should receive the same groove. Set the intensity with Intensity (%) and the maximum time shift with Max shift (ms). Apply groove applies both. Hear sampler groove lets you hear the result on the separate headphone output.

## Transferring an Audio Phrase to Melody Notes
1. First, confirm the scene tempo. In the library, select a recording with a clearly recognizable monophonic melody and open the Audio phrase tab. Select Original / isolated file or a prepared bass or vocal stem.
2. Limit the passage with Source start (s) and Duration (s) to a maximum of 60 seconds. Link selected audio links the excerpt to the scene. Hear original plays it in the headphones.
3. Transcribe selected track generates chord suggestions and replaces the existing melody events of the scene. Check the pitches and attacks in the Events tab. Set Approved for suitable notes and apply them with Update.
4. Compare the confirmed notes via Hear notes with the original passage. Export melody MIDI writes the melody to the selected output folder.

## Generate a bass or chord accompaniment
Use a four-bar scene with confirmed major or minor key, confirmed tempo, and confirmed melody notes. Click Generate bass and chord variants in the Accompaniment tab. Via Original only, Hear bass, and Hear chords, you compare the variants with the linked passage in the headphones. Stop preview ends the preview. Use bass or Use chords applies the desired accompaniment. Export accompaniment MIDI writes it as a MIDI file.

## Transfer notes to a different scale
In the Scale tab, select the root note and major or minor for the source and target scales. Click Map notes. Check the suggested changes. For a chromatic note or a note outside the MIDI range, Keep original pitch retains the previous pitch. For your own decision, enter the desired MIDI pitch and confirm with Use MIDI pitch.
Compare the source and target versions with Hear source and Hear target. Apply mapping applies the checked mapping to the scene. Discard discards the suggestion.
