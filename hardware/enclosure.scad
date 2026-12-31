// Millimetres. Parametric concept enclosure, print base and lid separately.
part = "base"; // [base,lid,assembly]
w=65; d=48; h=25; wall=2;
module base() {
  difference() {
    cube([w,d,h]);
    translate([wall,wall,wall]) cube([w-2*wall,d-2*wall,h]);
    translate([w/2-5,-1,7]) cube([10,4,6]); // cable exit
  }
  for(x=[5,w-5],y=[5,d-5])
    translate([x,y,wall]) difference() {
      cylinder(h=7,r=2.8,$fn=32);
      cylinder(h=8,r=1.1,$fn=24);
    }
}
module lid() {
  difference() {
    cube([w,d,3]);
    translate([w/2-13,d/2-7,-1]) cube([26,14,5]); // OLED viewing window
    for(x=[5,w-5],y=[5,d-5])
      translate([x,y,-1]) cylinder(h=5,r=1.5,$fn=24);
  }
}
if(part=="base") base();
if(part=="lid") lid();
if(part=="assembly") { base(); translate([0,0,h]) lid(); }
