# KayakHotelReviews

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**market** | **String** | The country site asked. | 
**hotel_id** | **i64** |  | 
**total_results** | **i64** | Results of the search before filters. | 
**page** | **i64** | The page, from 1. | 
**has_more** | **bool** | There is a next page. | 
**summary** | Option<[**models::KayakReviewSummary**](KayakReviewSummary.md)> | Comes with the first page. | 
**reviews** | [**Vec<models::KayakReview>**](KayakReview.md) |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


