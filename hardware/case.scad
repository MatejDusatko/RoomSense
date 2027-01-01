// Concept enclosure in millimetres. Measure components before printing.
part="base"; // [base,lid,assembly]
w=85; d=60; h=30; wall=2;
module base() {
  difference() {
    cube([w,d,h]);
    translate([wall,wall,wall]) cube([w-2*wall,d-2*wall,h]);
    for(x=[12:5:w-12]) translate([x,-1,12]) cube([2,4,10]);
    translate([w/2-6,d-3,7]) cube([12,4,7]);
  }
}
module lid() {
  difference() {
    cube([w,d,3]);
    translate([w/2-13,d/2-7,-1]) cube([26,14,5]);
    for(x=[8:5:28]) translate([x,8,-1]) cube([2,15,5]);
  }
}
if(part=="base") base();
if(part=="lid") lid();
if(part=="assembly") { base(); translate([0,0,h]) lid(); }
