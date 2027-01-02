# KayakFlightSegment

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**airline** | [**models::KayakAirline**](KayakAirline.md) |  | 
**flight_number** | **String** |  | 
**operated_by** | Option<**String**> |  | 
**departure_airport** | [**models::KayakAirport**](KayakAirport.md) |  | 
**arrival_airport** | [**models::KayakAirport**](KayakAirport.md) |  | 
**departure_time** | **String** | Local time of the airport, without an offset. | 
**arrival_time** | **String** | Local time of the airport, without an offset. | 
**duration_minutes** | **i64** |  | 
**aircraft** | Option<**String**> |  | 
**overnight** | **bool** |  | 
**layover_minutes** | Option<**i64**> | The wait before the next segment, null on the last one. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


