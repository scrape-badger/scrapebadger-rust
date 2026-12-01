# BraveResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**query** | **String** |  | 
**country** | **String** |  | 
**ui_language** | **String** |  | 
**safe_search** | **String** |  | 
**result_count** | **i32** |  | 
**results** | [**Vec<models::BraveResult>**](BraveResult.md) |  | 
**query_info** | [**std::collections::HashMap<String, serde_json::Value>**](serde_json::Value.md) | How Brave read the query (original and altered query, spellcheck, related queries, operators, safesearch) and the `applied_preferences`. | 
**source_url** | **String** | The Brave Search results page for the same request. | 
**fetched_at** | **String** |  | 
**fetched_utc** | **f64** |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


