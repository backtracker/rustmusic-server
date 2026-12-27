//! SOAP envelope helpers shared by the HTTP control endpoint.
//!
//! Builds well-formed SOAP responses (success + fault) and parses the
//! Browse request body into a `BrowseRequest`. Kept transport-agnostic so
//! the HTTP layer (`http/control.rs`) only handles routing.

use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};

use crate::core::dlna_server::content_directory::browse::{BrowseFlag, BrowseRequest};
use crate::utils::xml;

/// Build a `200 OK` SOAP envelope wrapping the given action's response payload.
/// `service` : the UPnP service the action belongs to (`ContentDirectory`, `ConnectionManager`).
pub fn soap_response(service: &str, action: &str, inner_xml: &str) -> Response {
    let body = format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/" s:encodingStyle="http://schemas.xmlsoap.org/soap/encoding/">
<s:Body>
<u:{action}Response xmlns:u="urn:schemas-upnp-org:service:{service}:1">
{inner_xml}
</u:{action}Response>
</s:Body>
</s:Envelope>"#
    );
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "text/xml; charset=\"utf-8\"")],
        body,
    )
        .into_response()
}

/// Build a SOAP `<Fault>` envelope with a UPnPError code/description.
pub fn soap_fault(code: u16, description: &str) -> Response {
    let body = format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/" s:encodingStyle="http://schemas.xmlsoap.org/soap/encoding/">
<s:Body>
<s:Fault>
<faultcode>s:Client</faultcode>
<faultstring>UPnPError</faultstring>
<detail>
<UPnPError xmlns="urn:schemas-upnp-org:control-1-0">
<errorCode>{code}</errorCode>
<errorDescription>{description}</errorDescription>
</UPnPError>
</detail>
</s:Fault>
</s:Body>
</s:Envelope>"#
    );
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        [(header::CONTENT_TYPE, "text/xml; charset=\"utf-8\"")],
        body,
    )
        .into_response()
}

/// Wrap a Browse result (DIDL XML + counts) into the SOAP `<BrowseResponse>`
/// payload. The DIDL must be embedded *escaped* inside `<Result>`.
pub fn browse_response(
    didl_xml: &str,
    number_returned: u32,
    total_matches: u32,
    update_id: u32,
) -> Response {
    let inner = format!(
        "<Result>{}</Result>\
         <NumberReturned>{}</NumberReturned>\
         <TotalMatches>{}</TotalMatches>\
         <UpdateID>{}</UpdateID>",
        xml::escape(didl_xml),
        number_returned,
        total_matches,
        update_id
    );
    soap_response("ContentDirectory", "Browse", &inner)
}

/// Best-effort parser for the SOAP Browse body. Defaults are applied only
/// when a tag is missing (the DLNA spec requires all four, but real-world
/// clients omit `RequestedCount` to mean "no limit").
pub fn parse_browse_request(body: &str) -> BrowseRequest {
    let object_id = xml::text(body, "ObjectID").unwrap_or_else(|| "0".to_string());
    let browse_flag = match xml::text(body, "BrowseFlag").as_deref() {
        Some("BrowseMetadata") => BrowseFlag::BrowseMetadata,
        _ => BrowseFlag::BrowseDirectChildren,
    };
    let starting_index = xml::text(body, "StartingIndex")
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(0);
    let requested_count = xml::text(body, "RequestedCount")
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(0);

    BrowseRequest {
        object_id,
        browse_flag,
        starting_index,
        requested_count,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_arguments_are_read_like_plain_ones() {
        // Contrôleurs .NET : chaque argument porte son type
        let body = r#"<s:Envelope><s:Body><u:Browse xmlns:u="x">
            <ObjectID xmlns:dt="urn:schemas-microsoft-com:datatypes" dt:dt="string">0/lib/1/albums</ObjectID>
            <BrowseFlag dt:dt="string">BrowseMetadata</BrowseFlag>
            <StartingIndex dt:dt="ui4">20</StartingIndex><RequestedCount>10</RequestedCount></u:Browse></s:Body></s:Envelope>"#;
        let request = parse_browse_request(body);
        assert_eq!((request.object_id.as_str(), request.browse_flag), ("0/lib/1/albums", BrowseFlag::BrowseMetadata));
        assert_eq!((request.starting_index, request.requested_count), (20, 10));
    }
}
