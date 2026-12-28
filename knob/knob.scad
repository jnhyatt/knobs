// Push-on knob for a WH148 pot on the knob board. All sizes are in mm.
// Prints upside down, as drawn, without supports.

/* [Your pot] */
// "splined" has fine teeth and a slot. "D" is round with one flat side.
shaft = "splined"; // [splined, D]
// From the pot's mounting face (where the thread starts) to the tip: usually 15 or 20
shaft_length = 15;

/* [Fit] */
// Added to the 6 mm shaft diameter. Raise it if the knob is too tight, lower it if it's loose.
fit = 0.1;

/* [Look] */
// Knobs are 22 mm apart, and the case's cap is 10 mm from the nearest shaft, so stay under 19.
diameter = 17;
flutes = 12;

/* [Hidden] */
// From the KLS WH148 datasheet.
shaft_d = 6;
slot = 1;                                // width of the slot in a splined shaft
flat = 4.5;                              // thickness of a D shaft across its flat
shaped_length = shaft_length > 15 ? 12 : 7; // length of the splines or the flat
thread_d = 7;
thread_length = 6.2;

mount = 2.4;   // the lid, between the pot and the nut
gap = 0.6;     // from the lid to the bottom of the knob
nut_d = 12.8;  // room for the nut and washer inside the knob
nut_height = 3.2;
roof = 2;
chamfer = 1;
line = 1.2;    // width of the pointer
line_depth = 0.6;

bore_depth = shaft_length - mount - gap;
height = bore_depth + roof;
thread_depth = thread_length - mount - gap + 0.6;
bore_d = shaft_d + fit;
eps = 0.01;
$fn = 96;

// The top face is at z = 0 and the pointer is towards +y.
module knob() {
    difference() {
        body();
        translate([0, 0, roof]) shaft_hole();
        translate([0, 0, height - nut_height + gap]) cylinder(d = nut_d, h = nut_height);
        translate([0, 0, height - thread_depth]) cylinder(d = thread_d + 0.8, h = thread_depth + eps);
        pointer();
    }
}

module body() {
    difference() {
        union() {
            cylinder(d1 = diameter - 2 * chamfer, d2 = diameter, h = chamfer + eps);
            translate([0, 0, chamfer]) cylinder(d = diameter, h = height - chamfer);
        }
        // Spaced so that the pointer falls between two flutes.
        for (i = [0 : flutes - 1])
            rotate(90 + (i + 0.5) * 360 / flutes)
                translate([diameter / 2 + 0.9, 0, -eps]) cylinder(r = 1.5, h = height + 2 * eps, $fn = 32);
    }
}

module shaft_hole() {
    difference() {
        cylinder(d = bore_d, h = bore_depth + eps);
        // At full counter-clockwise, the slot is square to where the pointer should be, and the
        // flat faces that way. Both parts stop short of where the shaft becomes round.
        if (shaft == "splined")
            translate([-shaft_d, -(slot - 0.2) / 2, -eps]) cube([2 * shaft_d, slot - 0.2, shaped_length - 0.5]);
        else
            translate([-shaft_d, flat - shaft_d / 2 + fit / 2, -eps]) cube([2 * shaft_d, shaft_d, shaped_length - 0.5]);
    }
}

module pointer() {
    translate([-line / 2, 1.5, -eps]) cube([line, diameter, line_depth]);
}

knob();
