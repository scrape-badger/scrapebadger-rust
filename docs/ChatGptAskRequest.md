# ChatGptAskRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**prompt** | **String** | The prompt to send to ChatGPT (max 4096 characters). | 
**country** | Option<**String**> | ISO-3166 alpha-2 country to ask from, e.g. 'US', 'GB', 'DE'. | [optional]
**web_search** | Option<**String**> | auto (let ChatGPT decide) | force (ask it to browse) | off (answer from memory). `web_search_triggered` in the response always reports what actually happened. | [optional][default to auto]
**image_url** | Option<**String**> | Public http(s) URL of an image to attach to the prompt. ChatGPT reads it and answers about it. POST also accepts `image_base64`. Exactly one of the two. | [optional]
**image_base64** | Option<**String**> | The picture to attach, base64-encoded, instead of image_url. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


