# GrokBrandVisibilityRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**prompt** | **String** | Buyer or category prompt to send to Grok. | 
**brand** | **String** | Brand name to measure. | 
**competitors** | Option<**Vec<String>**> | Competitor brand names. | [optional]
**brand_domain** | Option<**String**> | Brand domain for citation rank. | [optional]
**mode** | Option<**String**> | Assistant mode: auto (answers in fast mode), fast, or expert. expert can answer 503 (not billed) asking you to retry with mode=fast. | [optional][default to auto]
**web_search** | Option<**String**> | Web and X search mode. | [optional][default to force]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


