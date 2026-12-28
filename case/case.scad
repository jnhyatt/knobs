// Case for the knob board: a tray, a lid the pots bolt to, and a cap over the Super Mini.
// All sizes are in mm. Print one part at a time, as drawn, without supports.

part = "assembly"; // [assembly, tray, lid, cap]

/* [Measure these on your parts] */
// Depth of a pot's body, from its back to the face the thread starts at
pot_body = 9.2;
// From the knob board up to the underside of the Super Mini, once it is plugged into its sockets
module_height = 11;

/* [Look] */
// Marks around each knob
ticks = true;

/* [Hidden] */
eps = 0.01;
$fn = 64;

// The board. x and y are as in KiCad, but with y negative, so
// that the case isn't mirrored. z = 0 is the side the parts are on.
board = [100, 70, 1.6];
pots = [for (y = [32.5, 60.9], x = [10, 32, 68, 90]) [x, -y]];
screws = [[4, -4], [96, -4], [21, -66.4], [79, -66.4]];
usb_x = 48.77;
module_end = 21.7;   // how far the Super Mini reaches in from the USB edge
usb_face = 1.9;      // how far its connector sticks out past the board

wall = 2;
gap = 0.5;           // around the board
floor = 2;
under = 3.5;         // room for the leads under the board
lid_t = 2.4;
r = 3;               // outside corners
edge = 0.6;          // chamfers

x0 = -gap - wall;
x1 = board.x + gap + wall;
y0 = -board.y - gap - wall;
y1 = gap + wall;
board_z = -board.z;
bottom = board_z - under - floor;
lid_z = pot_body;
lid_top = lid_z + lid_t;

// M2.5 x 12 pan head screws, up through the tray and board into the lid.
head_d = 5.6;
seat_z = bottom + 2.6;
pilot_d = 2.1;       // the screws cut their own thread

// Cap. Its rim rests on the lid and the part below that sits in the lid's opening. There is 1 mm to
// spare behind the Super Mini, so the cap can drop past the USB connector and then slide over it.
cap_x = [37, 63];
cap_y = -25.2;
cap_corner = 2;
rim = 1;
fit = 0.1;
cap_wall = 2.1;
usb_z = module_height + 1 + 1.6;   // the module's own board, then half the connector
cap_top = module_height + 1 + 3.2 + 1.2 + 1.8;

module outline(d = 0) {
    offset(r) translate([x0 + r - d, y0 + r - d]) square([x1 - x0 - 2 * r + 2 * d, y1 - y0 - 2 * r + 2 * d]);
}

// A slab of the case's outline with chamfered edges.
module slab(z, h, low, high) {
    hull() {
        translate([0, 0, z]) linear_extrude(eps) outline(-low);
        translate([0, 0, z + low]) linear_extrude(h - low - high) outline();
        translate([0, 0, z + h - eps]) linear_extrude(eps) outline(-high);
    }
}

module tray() {
    difference() {
        union() {
            difference() {
                slab(bottom, lid_z - bottom, edge, 0.3);
                translate([-gap, -board.y - gap, bottom + floor]) cube([board.x + 2 * gap, board.y + 2 * gap, 50]);
            }
            for (s = screws) translate([s.x, s.y, 0]) intersection() {
                union() {
                    translate([0, 0, bottom + eps]) cylinder(d = 5.8, h = board_z - bottom - eps);
                    translate([0, 0, bottom + eps]) cylinder(d1 = 13, d2 = 5.8, h = 4.2);
                }
                // The posts blend into the walls but stay inside them.
                translate([x0 + wall / 2 - s.x, y0 + wall / 2 - s.y, bottom]) cube([x1 - x0 - wall, y1 - y0 - wall, 50]);
            }
            // Holds the board up where the USB plug pushes, between the two rows of pins.
            translate([44.5, -2.5, bottom + eps]) cube([6, 2.5 + gap + eps, board_z - bottom - eps]);
        }
        for (s = screws) translate([s.x, s.y, 0]) {
            translate([0, 0, bottom - eps]) cylinder(d = head_d, h = seat_z - bottom);
            // The 0.2 mm skin lets the hole print without supports. The screw pushes through it.
            translate([0, 0, seat_z + 0.2]) cylinder(d = 2.9, h = 50);
        }
        // For 8 mm stick-on feet.
        for (x = [16, board.x - 16], y = [-7, -52]) translate([x, y, bottom - eps]) cylinder(d = 8.6, h = 0.6);
    }
}

module lid() {
    difference() {
        union() {
            slab(lid_z, lid_t, 0.3, edge);
            for (s = screws) translate([s.x, s.y, 0]) cylinder(d = 5.8, h = lid_z + eps);
        }
        for (s = screws) translate([s.x, s.y, -eps]) {
            cylinder(d = pilot_d, h = lid_z);
            cylinder(d1 = pilot_d + 0.8, d2 = pilot_d, h = 0.6);
        }
        for (p = pots) translate([p.x, p.y, 0]) {
            cylinder(d = 7.4, h = 50);
            // Pockets for the pot's locating tab, on either side.
            for (s = [-1, 1]) translate([s * 7.8, 0, lid_z + 1]) cube([2, 3.6, 2 + 2 * eps], center = true);
            if (ticks) for (a = [-150 : 50 : 150]) rotate(-a)
                translate([-0.4, 10, lid_top - 0.4]) cube([0.8, abs(a) == 150 || a == 0 ? 2 : 1.4, 1]);
        }
        linear_extrude(50) cap_plan(rim - fit, 50);
    }
}

// The cap from above, shrunk on three sides. The USB side stays at y = back.
module cap_plan(inset, back = y1) {
    intersection() {
        offset(delta = -inset) polygon([
            [cap_x[0], 100], [cap_x[0], cap_y + cap_corner], [cap_x[0] + cap_corner, cap_y],
            [cap_x[1] - cap_corner, cap_y], [cap_x[1], cap_y + cap_corner], [cap_x[1], 100]]);
        translate([0, back - 100]) square(100);
    }
}

module cap() {
    difference() {
        union() {
            hull() {
                translate([0, 0, lid_top]) linear_extrude(cap_top - lid_top - 1.2) cap_plan(0);
                translate([0, 0, cap_top - 1]) linear_extrude(1) cap_plan(1.2, y1 - 0.6);
            }
            translate([0, 0, lid_z]) linear_extrude(5) cap_plan(rim);
        }
        translate([0, 0, lid_z - eps]) linear_extrude(cap_top - 1.8 - lid_z) cap_plan(cap_wall, y1 - 1.4);
        translate([usb_x, y1, usb_z]) {
            slot(10.4, 4.4, 10);
            // Thins the wall so that a plug can go all the way in.
            slot(13, 7.6, 2 * (y1 - usb_face));
        }
    }
}

// A rounded slot through the USB wall.
module slot(w, h, depth) {
    rotate([90, 0, 0]) linear_extrude(depth, center = true)
        offset(h * 0.45) square([w - h * 0.9, h * 0.1], center = true);
}

if (part == "tray") translate([0, 0, -bottom]) tray();
if (part == "lid") translate([0, 0, lid_top]) rotate([180, 0, 0]) lid();
if (part == "cap") translate([0, 0, cap_top]) rotate([180, 0, 0]) cap();
if (part == "assembly") {
    color("#30343a") tray();
    color("#e8e4da") lid();
    color("#d9542b") cap();
}
