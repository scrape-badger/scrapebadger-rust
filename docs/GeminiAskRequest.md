# GeminiAskRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**prompt** | **String** | The prompt to send to Gemini (max 4096 characters). | 
**country** | Option<**String**> | ISO-3166 alpha-2 country to ask from, e.g. 'US', 'GB', 'DE'. | [optional]
**web_search** | Option<**String**> | auto (let Gemini decide) | force (ask it to browse) | off (answer from memory). `web_search_triggered` in the response always reports what actually happened. | [optional][default to auto]
**image_url** | Option<**String**> | UNAVAILABLE: Gemini does not answer image questions through this API, so this returns 422 immediately (not billed). Use /v1/chatgpt/ask for image input. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


