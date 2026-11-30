1. Recommended implementation order
1. Access Points
   - POST /aps – Create DONE
   - GET /aps – List DONE
   - GET /aps/{id} – Get DONE
   - PATCH /aps/{id} – Update DONE
   - DELETE /aps/{id} – Delete
2. BSSID assignments
   - PUT /aps/{id}/bssids/{bssid} – Assign
   - GET /aps/{id}/bssids/{bssid} – Get
   - DELETE /aps/{id}/bssids/{bssid} – Unassign
3. Floors
   - POST /floors – Create
   - GET /floors – List
   - GET /floors/{id} – Get
   - PATCH /floors/{id} – Update
   - DELETE /floors/{id} – Delete
4. Floor plans
   - PUT /floors/{id}/plan – Upload
   - GET /floors/{id}/plan – Retrieve
   - DELETE /floors/{id}/plan – Delete