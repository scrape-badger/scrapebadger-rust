# AutoScout24SearchResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**market** | **String** |  | 
**source_url** | **String** |  | 
**total_results** | **i64** |  | 
**total_pages** | **i64** |  | 
**page** | **i64** |  | 
**page_size** | Option<**i64**> |  | [optional][default to 20]
**has_next_page** | **bool** |  | 
**next_page** | Option<**i64**> |  | 
**pagination_cap** | Option<**i64**> |  | [optional][default to 200]
**results** | [**Vec<models::AutoScout24Listing>**](AutoScout24Listing.md) |  | 
**filters** | [**std::collections::HashMap<String, serde_json::Value>**](serde_json::Value.md) |  | 
**applied_filters** | [**std::collections::HashMap<String, serde_json::Value>**](serde_json::Value.md) |  | 
**latency_ms** | **i64** |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


