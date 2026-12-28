# YelpSearchResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**market** | **String** |  | 
**query** | Option<**String**> |  | 
**location** | **String** |  | 
**location_resolved** | [**models::YelpResolvedLocation**](YelpResolvedLocation.md) |  | 
**did_you_mean** | Option<**String**> |  | [optional]
**query_matched** | **bool** | False when Yelp could not place the query; results are then Yelp's broader ranking for the location, as Yelp shows them. | 
**total_results** | **i64** | Yelp's reported total; at most 110 are browsable. | 
**page** | **i64** |  | 
**page_size** | **i64** |  | 
**total_pages** | **i64** |  | 
**has_next_page** | **bool** |  | 
**next_page** | Option<**i64**> |  | [optional]
**results** | [**Vec<models::YelpBusiness>**](YelpBusiness.md) |  | 
**ads** | [**Vec<models::YelpBusiness>**](YelpBusiness.md) |  | 
**filters** | [**std::collections::HashMap<String, models::YelpFilterGroup>**](YelpFilterGroup.md) |  | 
**related_searches** | [**Vec<models::YelpLink>**](YelpLink.md) |  | 
**source_url** | **String** |  | 
**fetched_at** | **String** |  | 
**fetched_utc** | **f64** |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


