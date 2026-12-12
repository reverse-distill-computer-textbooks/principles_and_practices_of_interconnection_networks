`timescale 1ns/1ps
module rr4_tb;
    logic clk=0, rst=0, accept=0;
    logic [3:0] request=0;
    wire [3:0] grant;
    integer s,m,a,expected,j,distance,min_dist,checks=0;
    rr4 dut(.clk(clk),.rst(rst),.request(request),.accept(accept),.grant(grant));
    task automatic tick;
        #2; clk=1; #2; clk=0; #1;
    endtask
    initial begin
        for (s=0;s<4;s=s+1)
          for (m=0;m<16;m=m+1)
            for (a=0;a<2;a=a+1) begin
                rst=1; tick(); rst=0;
                // Establish the starting position through the public interface.
                request=4'b0001 << ((s+3)%4); accept=1; tick();
                request=m[3:0]; accept=a[0]; #1;
                expected=-1; min_dist=4;
                for (j=0;j<4;j=j+1) begin
                   distance=(j-s+4)%4;
                   if (request[j] && distance<min_dist) begin
                       expected=j; min_dist=distance;
                   end
                end
                if (grant !== ((expected<0) ? 4'b0000 : (4'b0001 << expected)))
                    $fatal(1,"incorrect offer: start=%0d mask=%0d",s,m);
                tick(); request=4'b1111; #1;
                if (grant !== (4'b0001 << ((a && expected>=0) ? ((expected+1)%4) : s)))
                    $fatal(1,"incorrect accepted/idle transition");
                checks=checks+1;
            end
        rst=1; tick(); rst=0; request=4'b1111;
        for (j=0;j<12;j=j+1) begin
            // A stalled slot must not consume the offered turn.
            accept=0; #1; tick();
            if (grant !== (4'b0001 << (j%4))) $fatal(1,"rotation under stall");
            accept=1; tick();
        end
        $display("PASS: %0d transitions and 12 accepted round-robin turns",checks);
        $finish;
    end
endmodule
