# ReviewsResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**business** | [**models::BusinessRef**](BusinessRef.md) |  | 
**reviews** | [**Vec<models::Review>**](Review.md) |  | 
**page** | **i64** |  | 
**total_pages** | **i64** | Pages reachable, at most 10. | 
**total_reviews** | **i64** | Reviews matching the filters. | 
**has_more** | **bool** |  | 
**filters** | [**models::AppliedFilters**](AppliedFilters.md) |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


