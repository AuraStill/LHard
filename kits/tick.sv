module tick #(parameter integer N=4)(input logic clk,rst,en,output logic pulse);
  localparam integer W = N > 1 ? $clog2(N) : 1;
  logic [W-1:0] count;
  always_ff @(posedge clk) begin
    pulse <= 0;
    if (rst) count <= 0;
    else if (en) begin
      if (count==N-1) begin pulse<=1; count<=0; end
      else count<=count+1'b1;
    end
  end
endmodule

`ifndef SYNTHESIS
module tb;
  parameter integer N=4;
  logic clk=0,rst=1,en=0,pulse;
  integer valid=0;
  tick #(.N(N)) dut(.*);
  always #5 clk=~clk;
  initial begin
    @(negedge clk);
    if(pulse!==0) $fatal(1,"reset");
    rst=0;
    for(integer i=0;i<32;i=i+1) begin
      en=(i%5!=2);
      if(en) valid=valid+1;
      @(negedge clk);
      if(pulse!==(en && valid%N==0)) $fatal(1,"cycle %0d",i);
    end
    $display("PASS");
    $finish;
  end
endmodule
`endif
