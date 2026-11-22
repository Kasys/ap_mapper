Project: WLAN AP Mapper tool

Project Premise:
The tool should function as a WLAN Access Point Survey and Mapping Application. It should combine live Wi-Fi discovery with a visual mapping interface, allowing individual access points to be identified, named, and positioned on a floorplan or other background image.

Used tools:
- Web frontend: HTML, CSS, Vanilla Javascript, SVG
- Rust HTTP backend
  axum  	    HTTP server and REST API
  tokio	        Async runtime
  serde	        JSON serialization
  serde_json	JSON storage
  windows	    Windows API bindings
  tower-http	Static file serving and HTTP utilities
- Windows WLAN API

Storage model:
- bssids.json
{
  "00:11:22:33:44:01": {
    "ssid": "Corporate",
    "band": "2.4 GHz",
    "frequency": 2412,
    "ap_id": "ap-001"
  },
  "00:11:22:33:44:02": {
    "ssid": "Corporate",
    "band": "5 GHz",
    "frequency": 5180,
    "ap_id": "ap-001"
  },
  "00:11:22:33:44:03": {
    "ssid": "Guest",
    "band": "2.4 GHz",
    "frequency": 2412,
    "ap_id": "ap-001"
  },
  "00:11:22:33:44:04": {
    "ssid": "Guest",
    "band": "5 GHz",
    "frequency": 5180,
    "ap_id": "ap-001"
  }
}

- aps.json
{
  "ap-001": {
    "name": "Office AP 01",
    "description": "Main office corridor",
    "floor_id": "floor1",
    "position": {
      "x": 0.45,
      "y": 0.28
    }
  },
  "ap-002": {
    "name": "Meeting Room AP",
    "description": "Meeting room 1.02",
    "floor_id": "floor1",
    "position": {
      "x": 0.72,
      "y": 0.61
    }
  },
  "ap-003": {
    "name": "Unplaced AP",
    "description": "",
    "floor_id": null,
    "position": null
  }
}

- floors.json
{
  "floor1": {
    "name": "First Floor",
    "image": "maps/floor1.png"
  },
  "floor2": {
    "name": "Second Floor",
    "image": "maps/floor2.png"
  }
}