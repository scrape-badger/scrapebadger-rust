# Business

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **String** | Trustpilot business unit id. | 
**name** | **String** |  | 
**domain** | **String** | The name to pass to the other endpoints. | 
**trustpilot_url** | **String** |  | 
**website_url** | Option<**String**> |  | [optional]
**logo_url** | Option<**String**> |  | [optional]
**trust_score** | Option<**f64**> | TrustScore, 1.0-5.0. | [optional]
**stars** | Option<**f64**> | Star rating shown, in half stars. | [optional]
**review_count** | **i64** |  | 
**review_count_last_12_months** | Option<**i64**> |  | [optional]
**rating_distribution** | Option<[**models::RatingDistribution**](RatingDistribution.md)> |  | [optional]
**categories** | [**Vec<models::Category>**](Category.md) |  | 
**category_path** | [**Vec<models::CategoryLevel>**](CategoryLevel.md) | The primary category's path, top level first. | 
**country_code** | Option<**String**> |  | [optional]
**is_claimed** | **bool** |  | 
**claimed_at** | Option<**String**> |  | [optional]
**is_closed** | **bool** |  | 
**is_temporarily_closed** | **bool** |  | 
**is_collecting_reviews** | **bool** |  | 
**verification** | [**models::Verification**](Verification.md) |  | 
**reply_behavior** | Option<[**models::ReplyBehavior**](ReplyBehavior.md)> |  | [optional]
**contact** | [**models::Contact**](Contact.md) |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


