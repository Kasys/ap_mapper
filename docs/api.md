The operations should distinguish between persistent configuration and temporary scan observations. Floors, APs, and their configured BSSIDs are persistent resources. Scan results are observations; discovering a BSSID should not automatically make it part of the configured network map.

For the API, use complete resource representations on individual-resource endpoints and compact representations on collection and relationship endpoints. This avoids returning unnecessarily large nested objects while keeping the API convenient.
1. Floors
GET /api/floors
Return a list with summary details, not the full AP objects.
{
  "floors": [
    {
      "id": "floor-1",
      "name": "Ground Floor",
      "image": "ground-floor.png",
      "ap_count": 5
    }
  ]
}


ap_count is useful for the UI and inexpensive for the backend to calculate.
POST /api/floors
Create a floor and return the complete created resource, including its generated ID.
{
  "name": "Ground Floor",
  "image": "ground-floor.png"
}


Response: 201 Created
{
  "id": "floor-1",
  "name": "Ground Floor",
  "image": "ground-floor.png",
  "ap_count": 0
}


Returning the full resource is preferable to returning only the ID. The frontend can immediately use the returned representation without another request.
PATCH /api/floors/{id}
Use PATCH for partial updates. Use PUT only if you intend to replace the entire resource.

For example:
{
  "name": "First Floor"
}


Return the updated floor representation with 200 OK.
DELETE /api/floors/{id}
I recommend not deleting the APs when deleting a floor.

An AP is a physical device. A floor is where it is currently located. Deleting a floor should therefore set the affected APs' floor_id to null, preserving the APs and their BSSIDs.

Return 204 No Content.

If you later want to prevent accidental mass changes, you can reject deletion when APs are assigned and require the client to move or unlink them first. For this application, automatic unlinking is simpler.
GET /api/floors/{id}
Return the floor and a list of compact AP representations.
{
  "id": "floor-1",
  "name": "Ground Floor",
  "image": "ground-floor.png",
  "aps": [
    {
      "id": "ap-1",
      "name": "Reception AP",
      "position": {
        "x": 0.45,
        "y": 0.30
      }
    }
  ]
}


The AP entries should include the fields needed to display them on the floorplan: ID, name, and position. Don't include their BSSIDs here.
2. Access points
GET /api/aps
Return compact AP summaries. Include enough information for lists and selection controls.
{
  "aps": [
    {
      "id": "ap-1",
      "name": "Reception AP",
      "description": "Main reception area",
      "floor_id": "floor-1",
      "position": {
        "x": 0.45,
        "y": 0.30
      },
      "bssid_count": 3
    }
  ]
}


Don't include the BSSID objects in this response. The bssid_count gives the UI useful information without nesting another resource collection.
POST /api/aps
Create an AP and return its complete representation with 201 Created.
{
  "name": "Reception AP",
  "description": "Main reception area",
  "floor_id": "floor-1",
  "position": {
    "x": 0.45,
    "y": 0.30
  },
  "bssids": [
    {
      "mac": "AA:BB:CC:DD:EE:FF",
      "ssid": "Office-WiFi",
      "band": "5GHz",
      "frequency": 5180
    }
  ]
}


I would allow bssids to be optional. This supports creating an AP before its radios have been identified.

There is one important distinction: the BSSID MAC address identifies the wireless interface. SSID, band, and frequency are associated metadata, and some of these values can change. The backend should validate the MAC address and prevent the same BSSID from being assigned to multiple APs.
PATCH /api/aps/{id}
Use this to update AP properties such as:
- Name
- Description
- Floor assignment
- Position
I would keep BSSID assignment out of the generic AP update operation once the API grows. It is a relationship with its own validation and behavior.

For example:
{
  "name": "Reception Access Point",
  "floor_id": "floor-2",
  "position": {
    "x": 0.5,
    "y": 0.4
  }
}


Return the updated AP representation with 200 OK.
BSSID relationship operations
Use explicit endpoints for adding and removing BSSIDs:
POST   /api/aps/{id}/bssids
DELETE /api/aps/{id}/bssids/{mac}


The POST request can contain the BSSID details:
{
  "mac": "AA:BB:CC:DD:EE:FF",
  "ssid": "Office-WiFi",
  "band": "5GHz",
  "frequency": 5180
}


This makes the meaning clear: the operation assigns a BSSID to an AP. The backend can reject an assignment if that BSSID already belongs to another AP.

You can still accept an optional bssids array during initial AP creation as a convenience. For subsequent changes, use the relationship endpoints.
DELETE /api/aps/{id}
Delete the AP, but do not delete the BSSID records automatically.

Instead, unlink them by setting their ap_id to null. This preserves the BSSID information and allows it to be assigned to another AP later.

Return 204 No Content.
GET /api/aps/{id}
Return the full AP representation, including its linked BSSIDs.
{
  "id": "ap-1",
  "name": "Reception AP",
  "description": "Main reception area",
  "floor_id": "floor-1",
  "position": {
    "x": 0.45,
    "y": 0.30
  },
  "bssids": [
    {
      "mac": "AA:BB:CC:DD:EE:FF",
      "ssid": "Office-WiFi",
      "band": "5GHz",
      "frequency": 5180
    }
  ]
}


For BSSIDs, include their identity and configured metadata: MAC, SSID, band, and frequency. Don't include transient scan information such as signal strength here. Signal strength belongs to a scan result, not to the persistent BSSID configuration.
3. What should happen to discovered BSSIDs?
Do not automatically save every BSSID encountered during scanning.

A scan tells you what is currently visible over the air. It does not tell you which devices belong in your managed AP map.

For example, a scan might discover:
- Your own APs.
- Neighboring businesses' APs.
- Personal hotspots.
- Temporary or rogue access points.
- Multiple BSSIDs belonging to the same physical AP.
Automatically persisting all of them would mix discovery data with your managed configuration.

I recommend three distinct concepts:
Concept	Meaning	Persistence
Scan result	A BSSID observed during a scan	Temporary
Known BSSID	A BSSID registered in your application	Persistent
AP assignment	The relationship between a known BSSID and an AP	Persistent

A scan result might look like:
{
  "mac": "AA:BB:CC:DD:EE:FF",
  "ssid": "Office-WiFi",
  "band": "5GHz",
  "frequency": 5180,
  "signal_strength": -62
}


The user can then explicitly assign that discovered BSSID to an AP. That operation creates or updates the persistent BSSID record.

This gives you a clean workflow:
1. The frontend starts a scan.
2. The backend returns discovered BSSIDs.
3. The frontend displays discovered BSSIDs, including those not yet configured.
4. The user selects a BSSID and assigns it to an AP.
5. The backend persists the BSSID and its AP relationship.
If you later want scan history, implement it separately. Don't make scan history part of the AP configuration.
4. Proposed API overview
Combining the decisions:
# Floors
GET     /api/floors
POST    /api/floors
GET     /api/floors/{id}
PATCH   /api/floors/{id}
DELETE  /api/floors/{id}

# Access points
File	    Endpoint
list.rs	  GET     /api/aps
create.rs	POST    /api/aps
get.rs	  GET     /api/aps/{id}
update.rs	PATCH   /api/aps/{id}
delete.rs	DELETE  /api/aps/{id}

# AP / BSSID relationships
POST    /api/aps/{id}/bssids
DELETE  /api/aps/{id}/bssids/{mac}

# Scanning
POST    /api/scans
GET     /api/scans/{id}/results


One final design rule: use 200 OK with the updated resource for successful PATCH operations, 201 Created with the created resource for POST, and 204 No Content for successful DELETE.

This gives you a consistent API where resource endpoints manage persistent configuration, relationship endpoints manage assignments, and scan endpoints manage temporary observations.