# AI Providers and Suggestions

You can get a suggestion for a selected track via Settings → Analysis Settings…. You choose which of the three functions you activate, which model responds, and whether it is allowed to assign a title and artist.

## Select and Connect Provider

Open Providers. Select the access method you want to use.

- Local Model Server. Start the server on your computer and click Detect Local AI. Select a match, check the Base URL and Model, and click Save. If your server is running on a different port, enter the address manually under New Provider.
- API Key. Click New Provider, select the template, and enter the Model and Key. For an external service, turn off Local AI only and confirm the external address if the form asks for it. Save and Test sends a small request. Costs may be incurred with the provider.
- ChatGPT Subscription. Under New Provider, select the OpenAI template and ChatGPT Subscription. Save the provider and start Continue with ChatGPT. Complete the authorization in the system browser. Fetch Models shows the models available for this access. Which ones are usable depends on your account.

## Understanding Features

- The Assistant provides a short text suggestion and can query the title and artist using a reading tool. To do this, select a model with chat and tools.
- Explanations provide a text suggestion based on the same metadata. A model with chat is sufficient for this. You decide which suggestions you try out in your set.
- Embeddings convert titles and artists into a numerical vector. With a model configured for embeddings, you can test how many dimensions it provides. The app displays this count to you.

## Suggestions for the Selected Track

1. Select a track in the library.
2. Open Settings → Analysis Settings… and select Assistant, Embeddings, or Explanations under Features.
3. Select the provider and model. With a cloud provider, the app displays the data class and asks for your consent for this assignment.
4. Click Assign and then Run for Selected Track. You will receive a suggestion for the selected track or the dimension of the generated vector. Streaming-capable models can display text while the response is being generated.

Cancel ends an ongoing request. The local library assistant, audio analysis, and playback also work without a provider.

## Manage credentials and resolve errors

- Only local AI restricts requests to its own computer. A server on the WLAN counts as external. The automatic search checks exclusively three local standard ports.
- Revoke sharing ends the cloud sharing for the assignment. Resolve with assignment disables the function.
- The session counter shows requests and the tokens reported by the provider. The optional token limit serves as a hint. The binding tariff limits and costs you see with the provider.
- An entered key can be replaced or deleted. When duplicating a provider, you enter its access separately. If you remove the provider, the app also deletes its credentials and assignments.
- Windows uses Credential Manager, macOS uses Keychain, and Linux uses Secret Service for the vault key. If the service is locked or missing, the AI page shows session operation. For permanent storage, you unlock the service, restart Dr. DJ Pro, and save the key.
- Disconnect account ends the local ChatGPT session and attempts revocation with OpenAI. If the app reports a pending revocation, you can remove the sharing in your account. Remove all AI credentials deletes the local keys and account data for all providers.
- Local provider not reachable. Check server, port, and loaded model. Then select the saved provider and click Test Connection.
- Authentication failed. Replace the key or log in to the account again.
- Model not found. Retrieve the provider's models and save the appropriate identifier.
- No cloud sharing. Check the global switch and the sharing settings for each feature.
- Provider reports a limit. Check your usage with the selected provider. Another provider is only used through your own selection.
