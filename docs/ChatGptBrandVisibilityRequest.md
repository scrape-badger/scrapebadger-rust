# ChatGptBrandVisibilityRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**prompt** | **String** | The prompt to ask ChatGPT. | 
**brand** | **String** | Brand name to look for in the answer. | 
**domain** | Option<**String**> | Brand domain, for citation matching. | [optional]
**aliases** | Option<**Vec<String>**> | Other names of the brand to count as mentions. | [optional]
**competitors** | Option<**Vec<String>**> | Competitor brand names to compare with. | [optional]
**country** | Option<**String**> | ISO-3166 alpha-2 country to ask from. | [optional]
**web_search** | Option<**String**> | auto | force | off | [optional][default to force]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


