# ReviewsResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**business** | [**models::BusinessRef**](BusinessRef.md) |  | 
**reviews** | [**Vec<models::Review>**](Review.md) |  | 
**page** | **i32** |  | 
**total_pages** | **i32** | Pages reachable, at most 10. | 
**total_reviews** | **i32** | Reviews matching the filters. | 
**has_more** | **bool** |  | 
**filters** | [**models::AppliedFilters**](AppliedFilters.md) | The filters Trustpilot applied. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


