# Review

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **String** |  | 
**url** | **String** |  | 
**title** | Option<**String**> |  | [optional]
**text** | **String** |  | 
**rating** | **i64** |  | 
**language** | Option<**String**> |  | [optional]
**published_at** | Option<**String**> |  | [optional]
**experienced_at** | Option<**String**> | Date of the experience. | [optional]
**updated_at** | Option<**String**> |  | [optional]
**likes** | **i64** |  | 
**source** | Option<**String**> | How the review was collected, e.g. Organic, Invitation. | [optional]
**is_verified** | **bool** |  | 
**verification_level** | Option<**String**> |  | [optional]
**verification_source** | Option<**String**> |  | [optional]
**consumer** | [**models::Consumer**](Consumer.md) |  | 
**reply** | Option<[**models::Reply**](Reply.md)> | The business's public reply. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


