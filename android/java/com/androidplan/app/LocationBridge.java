
package com.androidplan.app;

import android.app.Activity;
import android.content.pm.PackageManager;
import android.location.Location;
import android.location.LocationManager;
import android.Manifest;

public class LocationBridge {

    private static final int LOCATION_PERMISSION_REQUEST = 1001;

    public static String getLocation(Activity activity) {
        boolean fine =
            activity.checkSelfPermission(Manifest.permission.ACCESS_FINE_LOCATION)
                == PackageManager.PERMISSION_GRANTED;

        boolean coarse =
            activity.checkSelfPermission(Manifest.permission.ACCESS_COARSE_LOCATION)
                == PackageManager.PERMISSION_GRANTED;

        if (!fine && !coarse) {
            activity.requestPermissions(
                new String[] {
                    Manifest.permission.ACCESS_FINE_LOCATION,
                    Manifest.permission.ACCESS_COARSE_LOCATION
                },
                LOCATION_PERMISSION_REQUEST
            );
            return "PERMISSION_REQUIRED";
        }

        try {
            LocationManager manager =
                (LocationManager) activity.getSystemService(
                    Activity.LOCATION_SERVICE
                );

            Location location = null;

            if (fine) {
                location = manager.getLastKnownLocation(
                    LocationManager.GPS_PROVIDER
                );
            }

            if (location == null) {
                location = manager.getLastKnownLocation(
                    LocationManager.NETWORK_PROVIDER
                );
            }

            if (location == null) {
                return "LOCATION_UNAVAILABLE";
            }

            return location.getLatitude() + "," +
                   location.getLongitude();

        } catch (SecurityException | IllegalArgumentException e) {
            return "LOCATION_ERROR";
        }
    }
}
